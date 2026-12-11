use xsd_parser::{Config, IdentType};

use crate::utils::{generate_test, ConfigEx};

#[test]
fn generate_quick_xml() {
    generate_test(
        "tests/feature/trailing_content/schema.xsd",
        "tests/feature/trailing_content/expected/quick_xml.rs",
        Config::test_default()
            .with_quick_xml_deserialize()
            .with_generate([(IdentType::Element, "tns:Root")]),
    );
}

#[cfg(not(feature = "update-expectations"))]
mod quick_xml {
    include!("expected/quick_xml.rs");
}

#[cfg(not(feature = "update-expectations"))]
mod read {
    use xsd_parser_types::quick_xml::{DeserializeAsync, DeserializeSync, ErrorKind, SliceReader};

    use super::quick_xml::Root;

    #[test]
    fn accepts_trailing_misc() {
        for xml in [
            r#"<tns:Root xmlns:tns="http://example.com"/>  <!-- comment -->  <?pi data?>  "#,
            r#"<tns:Root xmlns:tns="http://example.com"><tns:Value>ok</tns:Value></tns:Root>
            <!-- trailing comment -->
            <?target instruction?>
            "#,
        ] {
            Root::deserialize(&mut SliceReader::new(xml)).unwrap();
        }
    }

    #[test]
    fn rejects_trailing_content_sync() {
        for xml in [
            r#"<tns:Root xmlns:tns="http://example.com"/><extra/>"#,
            r#"<tns:Root xmlns:tns="http://example.com"><tns:Value>ok</tns:Value></tns:Root><extra/>"#,
            r#"<tns:Root xmlns:tns="http://example.com"/>stray text"#,
            r#"<tns:Root xmlns:tns="http://example.com"/><![CDATA[x]]>"#,
            r#"<tns:Root xmlns:tns="http://example.com"/><?xml version="1.0"?>"#,
        ] {
            let err = Root::deserialize(&mut SliceReader::new(xml)).unwrap_err();
            assert!(
                matches!(err.kind, ErrorKind::UnexpectedEvent(_)),
                "input {xml:?}: unexpected error {err:?}"
            );
        }
    }

    #[tokio::test]
    async fn rejects_trailing_content_async() {
        let valid = r#"<tns:Root xmlns:tns="http://example.com"/> <!-- ok --> <?pi x?> "#;
        Root::deserialize_async(&mut SliceReader::new(valid))
            .await
            .unwrap();

        for xml in [
            r#"<tns:Root xmlns:tns="http://example.com"/><extra/>"#,
            r#"<tns:Root xmlns:tns="http://example.com"><tns:Value>ok</tns:Value></tns:Root>stray"#,
        ] {
            let err = Root::deserialize_async(&mut SliceReader::new(xml))
                .await
                .unwrap_err();
            assert!(
                matches!(err.kind, ErrorKind::UnexpectedEvent(_)),
                "input {xml:?}: unexpected error {err:?}"
            );
        }
    }
}
