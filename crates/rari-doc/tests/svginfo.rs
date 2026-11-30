/// Regression test for <https://github.com/mdn/rari/issues/1009>.
///
/// Verifies that `{{svginfo}}` element-group links use the correct anchor for
/// each locale, derived from the localized heading text via `anchorize()`.
/// When a translated page does not exist, the link must fall back to the en-US
/// anchor so the fragment points to an actual heading on the English page.
use std::fs;
use std::path::Path;

use rari_doc::templ::templs::invoke;
use rari_types::RariEnv;
use rari_types::globals::SETTINGS;
use rari_types::locale::Locale;
use rari_types::settings::Settings;

fn write_jsondata(root: &Path) {
    let jsondata = root.join("jsondata");
    fs::create_dir_all(&jsondata).unwrap();

    // Minimal SVG data for the `defs` element.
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

    // Localization entries required by svginfo() for both tested locales.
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

    // List separator required when rendering the category list.
    fs::write(
        jsondata.join("L10n-Common.json"),
        r#"{
  "listSeparator": {
    "en-US": ", "
  }
}"#,
    )
    .unwrap();
}

fn write_page(root: &Path, locale_folder: &str, slug: &str) {
    let path = root
        .join(locale_folder)
        .join(slug.to_lowercase())
        .join("index.md");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(
        path,
        format!("---\ntitle: SVG elements reference\nslug: {slug}\n---\n"),
    )
    .unwrap();
}

#[test]
fn svginfo_element_group_anchors() {
    // en-US pages live under content_root; translated pages under
    // content_translated_root.  Both roots need a _redirects.txt sentinel.
    let content = tempfile::tempdir().unwrap();
    let translated = tempfile::tempdir().unwrap();

    write_jsondata(content.path());

    fs::create_dir_all(content.path().join("en-us")).unwrap();
    fs::write(content.path().join("en-us/_redirects.txt"), "").unwrap();
    write_page(content.path(), "en-us", "Web/SVG/Reference/Element");

    fs::create_dir_all(translated.path().join("zh-cn")).unwrap();
    fs::write(translated.path().join("zh-cn/_redirects.txt"), "").unwrap();
    write_page(translated.path(), "zh-cn", "Web/SVG/Reference/Element");

    SETTINGS
        .set(Settings {
            content_root: content.path().to_path_buf(),
            content_translated_root: Some(translated.path().to_path_buf()),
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

    // zh-CN: translated page exists, so the localized anchor is used.
    // anchorize("动画元素") == "动画元素" (non-ASCII characters pass through).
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
