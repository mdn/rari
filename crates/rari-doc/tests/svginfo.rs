/// `{{svginfo}}` element-group anchors match the heading on the page the link resolves to.
///
/// Regression test for <https://github.com/mdn/rari/issues/1009>.
use std::fs;
use std::path::Path;

use rari_doc::templ::templs::invoke;
use rari_types::RariEnv;
use rari_types::globals::SETTINGS;
use rari_types::locale::Locale;
use rari_types::settings::Settings;

struct Case {
    name: &'static str,
    locale: Locale,
    expected_href: &'static str,
}

fn write_jsondata(root: &Path) {
    let jsondata = root.join("jsondata");
    fs::create_dir_all(&jsondata).unwrap();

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
    "zh-CN": "动画元素",
    "zh-TW": "動畫元素"
  }
}"#,
    )
    .unwrap();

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
    // Each locale root needs a `_redirects.txt` to be recognized.
    let content = tempfile::tempdir().unwrap();
    let translated = tempfile::tempdir().unwrap();

    write_jsondata(content.path());

    fs::create_dir_all(content.path().join("en-us")).unwrap();
    fs::write(content.path().join("en-us/_redirects.txt"), "").unwrap();
    write_page(content.path(), "en-us", "Web/SVG/Reference/Element");

    fs::create_dir_all(translated.path().join("zh-tw")).unwrap();
    fs::write(translated.path().join("zh-tw/_redirects.txt"), "").unwrap();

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

    for Case {
        name,
        locale,
        expected_href,
    } in [
        Case {
            name: "en-US",
            locale: Locale::EnUs,
            expected_href: "/en-US/docs/Web/SVG/Reference/Element#animation_elements",
        },
        Case {
            name: "zh-CN with translated page",
            locale: Locale::ZhCn,
            expected_href: "/zh-CN/docs/Web/SVG/Reference/Element#动画元素",
        },
        Case {
            name: "zh-TW without translated page",
            locale: Locale::ZhTw,
            expected_href: "/en-US/docs/Web/SVG/Reference/Element#animation_elements",
        },
    ] {
        let env = RariEnv {
            locale,
            slug: "Web/SVG/Reference/Element/defs",
            ..Default::default()
        };
        let (html, _) = invoke(&env, "svginfo", vec![]).unwrap();
        assert!(
            html.contains(&format!("href=\"{expected_href}\"")),
            "{name}: expected {expected_href} in:\n{html}"
        );
    }
}
