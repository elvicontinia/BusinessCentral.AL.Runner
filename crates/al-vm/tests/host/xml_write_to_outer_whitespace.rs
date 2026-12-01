//! `XmlDocument.WriteTo(OutStream)` of a document with white space or a comment outside its root element, as a file read
//! from disk has (a line end after the declaration, blank lines at the end). Not pinned by the corpus yet: every expected
//! value is what BC 29.0.54011.55616 answered to the probe of assumption `xml-write-to-outstream-outer-whitespace`
//! (test codeunit 69900 "Probe Xml Outer Whitespace"; each test names its shape, the six reads are its cells).

use al_builtins::assumptions::{Assumption, take_hits};
use al_builtins::native::Signal;
use al_builtins::value::Value;

const TABLE: &str = r#"
table 60010 "ALT Xml Outer Blob"
{
    fields
    {
        field(1; "Code"; Code[20]) { }
        field(3; Data; Blob) { }
    }
    keys { key(PK; "Code") { } }
}
"#;

/// The six reads of the probe: from text or from a stream, without options or with PreserveWhitespace true or false.
const READS: [&str; 6] = [
    "Text",
    "TextPreserveTrue",
    "TextPreserveFalse",
    "Stream",
    "StreamPreserveTrue",
    "StreamPreserveFalse",
];

/// Reads `xml` (`~` stands for a line feed, `^` for a carriage return) as `how` says, then answers as the probe does:
/// the document's child count and kinds, WriteTo(Text) with its line ends shown, and the bytes of WriteTo(OutStream) in hex.
fn cell(xml: &str, how: &str) -> Result<Value, Signal> {
    let read = match how {
        "Text" => "XmlDocument.ReadFrom(X, D);",
        "TextPreserveTrue" | "TextPreserveFalse" => "XmlDocument.ReadFrom(X, Opt, D);",
        "Stream" => "WriteBlob(B, X); B.Data.CreateInStream(I, TextEncoding::UTF8); XmlDocument.ReadFrom(I, D);",
        _ => "WriteBlob(B, X); B.Data.CreateInStream(I, TextEncoding::UTF8); XmlDocument.ReadFrom(I, Opt, D);",
    };
    let preserve = if how.ends_with("PreserveTrue") {
        "Opt.PreserveWhitespace := true;"
    } else if how.ends_with("PreserveFalse") {
        "Opt.PreserveWhitespace := false;"
    } else {
        ""
    };
    let src = format!(
        "{TABLE}\ncodeunit 50100 C {{
         procedure F(): Text var B: Record \"ALT Xml Outer Blob\" temporary; W: Record \"ALT Xml Outer Blob\" temporary;
           O: OutStream; I: InStream; D: XmlDocument; Opt: XmlReadOptions; N: XmlNode; L: XmlNodeList;
           X: Text; T: Text; K: Text; H: Text; Lf: Text[1]; Cr: Text[1]; V: Byte;
         begin Lf[1] := 10; Cr[1] := 13; X := '{xml}'.Replace('~', Lf).Replace('^', Cr); {preserve} {read}
           L := D.GetChildNodes();
           foreach N in L do
             if N.IsXmlElement() then K += 'E' else if N.IsXmlText() then K += 'T' else if N.IsXmlComment() then K += 'C' else K += '?';
           D.WriteTo(T);
           W.Data.CreateOutStream(O); D.WriteTo(O); W.Data.CreateInStream(I);
           while not I.EOS() do begin I.Read(V); H += CopyStr('0123456789ABCDEF', V div 16 + 1, 1) + CopyStr('0123456789ABCDEF', V mod 16 + 1, 1); end;
           exit(StrSubstNo('children=%1 kinds=%2 text=[%3] bytes=%4', L.Count(), K, T.Replace(Lf, '\\n').Replace(Cr, '\\r'), H)); end;
         local procedure WriteBlob(var B: Record \"ALT Xml Outer Blob\" temporary; X: Text) var O: OutStream;
         begin B.Data.CreateOutStream(O, TextEncoding::UTF8); O.WriteText(X); end; }}"
    );
    al_testkit::run_in(&src, "C", "F")
}

/// Every read in `reads` of `xml` answers `expected`, through the assumption.
fn check(xml: &str, reads: &[&str], expected: &str) {
    for how in reads {
        take_hits();
        match cell(xml, how) {
            Ok(Value::Text(s)) => assert_eq!(s.to_string(), expected, "{how}"),
            other => panic!("{how}: {other:?}"),
        }
        assert!(
            take_hits().contains(&Assumption::XmlWriteToOutstreamOuterWhitespace),
            "{how}: not flagged"
        );
    }
}

#[test]
fn decl_utf8_newline_root() {
    check(
        r#"<?xml version="1.0" encoding="UTF-8"?>~<a><b>1</b></a>"#,
        &READS,
        r#"children=2 kinds=TE text=[<?xml version="1.0" encoding="UTF-8"?>\r\n\r\n<a>\r\n  <b>1</b>\r\n</a>] bytes=EFBBBF3C3F786D6C2076657273696F6E3D22312E302220656E636F64696E673D225554462D38223F3E0D0A0D0A3C613E0D0A20203C623E313C2F623E0D0A3C2F613E"#,
    );
}

#[test]
fn decl_utf8_root_trailing_newlines() {
    check(
        r#"<?xml version="1.0" encoding="UTF-8"?><a><b>1</b></a>~~"#,
        &READS,
        r#"children=2 kinds=ET text=[<?xml version="1.0" encoding="UTF-8"?>\r\n<a>\r\n  <b>1</b>\r\n</a>\r\n\r\n] bytes=EFBBBF3C3F786D6C2076657273696F6E3D22312E302220656E636F64696E673D225554462D38223F3E0D0A3C613E0D0A20203C623E313C2F623E0D0A3C2F613E0D0A0D0A"#,
    );
}

#[test]
fn decl_utf8_cr_lf_both() {
    check(
        r#"<?xml version="1.0" encoding="UTF-8"?>^~<a>^~  <b>1</b>^~</a>^~"#,
        &READS,
        r#"children=3 kinds=TET text=[<?xml version="1.0" encoding="UTF-8"?>\r\n\r\n<a>\r\n  <b>1</b>\r\n</a>\r\n] bytes=EFBBBF3C3F786D6C2076657273696F6E3D22312E302220656E636F64696E673D225554462D38223F3E0D0A0D0A3C613E0D0A20203C623E313C2F623E0D0A3C2F613E0D0A"#,
    );
}

#[test]
fn decl_utf8_space_both() {
    check(
        r#"<?xml version="1.0" encoding="UTF-8"?> <a><b>1</b></a> "#,
        &READS,
        r#"children=3 kinds=TET text=[<?xml version="1.0" encoding="UTF-8"?>\r\n <a>\r\n  <b>1</b>\r\n</a> ] bytes=EFBBBF3C3F786D6C2076657273696F6E3D22312E302220656E636F64696E673D225554462D38223F3E0D0A203C613E0D0A20203C623E313C2F623E0D0A3C2F613E20"#,
    );
}

#[test]
fn decl_no_encoding_newline_root() {
    check(
        r#"<?xml version="1.0"?>~<a><b>1</b></a>~"#,
        &READS,
        r#"children=3 kinds=TET text=[<?xml version="1.0" encoding="utf-16"?>\r\n<a>\r\n  <b>1</b>\r\n</a>\r\n] bytes=EFBBBF3C3F786D6C2076657273696F6E3D22312E302220656E636F64696E673D227574662D38223F3E0D0A3C613E0D0A20203C623E313C2F623E0D0A3C2F613E0D0A"#,
    );
}

#[test]
fn decl_utf16_newline_root_is_refused() {
    // BC answers it when the document was read from a text, but fails at a read from a stream, which ReadFrom here does
    // not (probe cells DeclUtf16NewlineRoot_Stream*): the write cannot tell them apart, so it stays refused.
    let xml = r#"<?xml version="1.0" encoding="utf-16"?>~<a><b>1</b></a>~"#;
    for how in READS {
        match cell(xml, how) {
            Err(Signal::Unsupported(r)) => assert!(r.to_string().contains("WriteTo(OutStream)"), "{how}: {r:?}"),
            other => panic!("{how}: {other:?}"),
        }
    }
}

#[test]
fn no_decl_root_trailing_newline() {
    check(
        r#"<a><b>1</b></a>~"#,
        &READS,
        r#"children=2 kinds=ET text=[<?xml version="1.0" encoding="utf-16"?>\r\n<a>\r\n  <b>1</b>\r\n</a>\r\n] bytes=EFBBBF3C3F786D6C2076657273696F6E3D22312E302220656E636F64696E673D227574662D38223F3E0D0A3C613E0D0A20203C623E313C2F623E0D0A3C2F613E0D0A"#,
    );
}

#[test]
fn decl_utf8_comment_outside_root() {
    check(
        r#"<?xml version="1.0" encoding="UTF-8"?>~<!-- c -->~<a><b>1</b></a>~"#,
        &READS,
        r#"children=5 kinds=TCTET text=[<?xml version="1.0" encoding="UTF-8"?>\r\n\r\n<!-- c -->\r\n<a>\r\n  <b>1</b>\r\n</a>\r\n] bytes=EFBBBF3C3F786D6C2076657273696F6E3D22312E302220656E636F64696E673D225554462D38223F3E0D0A0D0A3C212D2D2063202D2D3E0D0A3C613E0D0A20203C623E313C2F623E0D0A3C2F613E0D0A"#,
    );
}
