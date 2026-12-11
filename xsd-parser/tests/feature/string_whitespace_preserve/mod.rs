use xsd_parser::{Config, IdentType};

use crate::utils::{generate_test, ConfigEx};

#[test]
fn generate_quick_xml() {
    generate_test(
        "tests/feature/string_whitespace_preserve/schema.xsd",
        "tests/feature/string_whitespace_preserve/expected/quick_xml.rs",
        Config::test_default()
            .with_quick_xml()
            .with_generate([(IdentType::Element, "tns:Root")]),
    );
}

#[cfg(not(feature = "update-expectations"))]
mod quick_xml {
    include!("expected/quick_xml.rs");
}

#[cfg(not(feature = "update-expectations"))]
mod read_write {
    use xsd_parser_types::quick_xml::{DeserializeSync, SerializeSync, SliceReader, Writer};

    use super::quick_xml::Root;

    #[test]
    fn preserves_string_whitespace_while_trimming_other_simple_types() {
        let xml = "<tns:Root xmlns:tns=\"http://example.com\">\
            <tns:Text>  padded value  </tns:Text>\
            <tns:Count>\n  42\n</tns:Count>\
            <tns:Flag>  true  </tns:Flag>\
        </tns:Root>";

        let root = Root::deserialize(&mut SliceReader::new(xml)).unwrap();
        assert_eq!(root.text, "  padded value  ");
        assert_eq!(root.count, 42);
        assert!(root.flag);

        let mut writer = Writer::new(Vec::new());
        root.serialize("tns:Root", &mut writer).unwrap();
        let written = String::from_utf8(writer.into_inner()).unwrap();

        let roundtrip = Root::deserialize(&mut SliceReader::new(&written)).unwrap();
        assert_eq!(roundtrip.text, "  padded value  ");
    }

    #[test]
    fn preserves_multiline_string_whitespace() {
        let xml = "<tns:Root xmlns:tns=\"http://example.com\">\
            <tns:Text>line1\n  line2\n</tns:Text>\
            <tns:Count>1</tns:Count>\
            <tns:Flag>false</tns:Flag>\
        </tns:Root>";

        let root = Root::deserialize(&mut SliceReader::new(xml)).unwrap();
        assert_eq!(root.text, "line1\n  line2\n");
    }
}
