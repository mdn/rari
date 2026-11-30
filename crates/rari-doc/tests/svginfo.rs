/// Integration test for the {{svginfo}} macro's element-group anchor generation.
///
/// Regression test for <https://github.com/mdn/rari/issues/1009>:
/// category-group links in `{{svginfo}}` used to always produce English
/// snake_case fragments (e.g. `#animation_elements`), even on localised pages.
/// The fix derives the fragment from the localised display text via
/// `RariApi::anchorize()`, matching the Markdown heading-ID path.
use std::fs;

use rari_doc::templ::templs::invoke;
use rari_types::RariEnv;
use rari_types::globals::SETTINGS;
use rari_types::locale::Locale;
use rari_types::settings::Settings;

/// Build the minimal `jsondata/` fixture tree under `root`.
/// Only data needed by `{{svginfo}}` for the `<defs>` element is written.
fn write_fixture(root: &std::path::Path) {
    let jsondata = root.join("jsondata");
    fs::create_dir_all(&jsondata).unwrap();

    // --- SVGData.json ---------------------------------------------------
    // Minimal entry for the `defs` element.  Uses "anyNumberOfElementsAnyOrder"
    // as an L10n copy-key for `permittedContent`, which is legal because
    // SVGDataDescription is `#[serde(untagged)]`.
    fs::write(
        jsondata.join("SVGData.json"),
        r#"{
  "elements": {
    "defs": {
      "categories": ["containerElement"],
      "content": {
        "description": "anyNumberOfElementsAnyOrder",
        "elements": ["animationElements"]
      },
      "attributes": [],
      "interfaces": []
    }
  }
}"#,
    )
    .unwrap();

    // --- L10n-SVG.json --------------------------------------------------
    // Provides the keys that svginfo() requires (categories, permittedContent,
    // anyNumberOfElementsAnyOrder) plus the group name used in the test
    // (animationElements) for two locales.
    fs::write(
        jsondata.join("L10n-SVG.json"),
        r#"{
  "categories": {
    "en-US": "Categories"
  },
  "permittedContent": {
    "en-US": "Permitted content"
  },
  "anyNumberOfElementsAnyOrder": {
    "en-US": "Any number of the following elements, in any order"
  },
  "animationElements": {
    "en-US": "Animation elements",
    "zh-CN": "动画元素"
  }
}"#,
    )
    .unwrap();

    // --- L10n-Common.json -----------------------------------------------
    // Provides listSeparator so the category list renders correctly.
    fs::write(
        jsondata.join("L10n-Common.json"),
        r#"{
  "listSeparator": {
    "en-US": ", "
  }
}"#,
    )
    .unwrap();

    fs::create_dir_all(root.join("en-us")).unwrap();
    fs::write(root.join("en-us/_redirects.txt"), "").unwrap();
}

#[test]
fn svginfo_anchor_matches_anchorize_of_localized_label() {
    let root = tempfile::tempdir().unwrap();
    write_fixture(root.path());

    SETTINGS
        .set(Settings {
            content_root: root.path().to_path_buf(),
            reader_ignores_gitignore: true,
            ..Default::default()
        })
        .unwrap();

    // en-US: anchorize("Animation elements") == "animation_elements"
    {
        let env = RariEnv {
            locale: Locale::EnUs,
            slug: "Web/SVG/Reference/Element/defs",
            ..Default::default()
        };
        let (html, _) = invoke(&env, "svginfo", vec![]).unwrap();
        assert!(
            html.contains("href=\"/en-US/docs/Web/SVG/Reference/Element#animation_elements\""),
            "en-US: expected #animation_elements in:\n{html}"
        );
    }

    // zh-CN: anchorize("动画元素") == "动画元素"  (non-ASCII, no stripping)
    {
        let env = RariEnv {
            locale: Locale::ZhCn,
            slug: "Web/SVG/Reference/Element/defs",
            ..Default::default()
        };
        let (html, _) = invoke(&env, "svginfo", vec![]).unwrap();
        assert!(
            html.contains("href=\"/zh-CN/docs/Web/SVG/Reference/Element#动画元素\""),
            "zh-CN: expected #动画元素 in:\n{html}"
        );
    }
}
