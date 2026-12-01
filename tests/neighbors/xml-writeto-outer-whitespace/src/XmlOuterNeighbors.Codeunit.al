codeunit 50300 "Xml Outer Neighbors"
{
    Subtype = Test;

    [Test]
    procedure LineFeedAfterDeclaration_StreamPreserveTrue()
    begin
        // Probe codeunit 69900, BC 29.0.54011.55616.
        Check(Bytes(Read('<?xml version="1.0" encoding="UTF-8"?>' + Lf() + '<a><b>1</b></a>', 'StreamPreserveTrue')), 'EFBBBF3C3F786D6C2076657273696F6E3D22312E302220656E636F64696E673D225554462D38223F3E0D0A0D0A3C613E0D0A20203C623E313C2F623E0D0A3C2F613E');
    end;

    [Test]
    procedure LineFeedsAfterRoot_Text()
    begin
        // Probe codeunit 69900, BC 29.0.54011.55616.
        Check(Bytes(Read('<?xml version="1.0" encoding="UTF-8"?><a><b>1</b></a>' + Lf() + Lf(), 'Text')), 'EFBBBF3C3F786D6C2076657273696F6E3D22312E302220656E636F64696E673D225554462D38223F3E0D0A3C613E0D0A20203C623E313C2F623E0D0A3C2F613E0D0A0D0A');
    end;

    [Test]
    procedure CrLfBothSides_StreamPreserveFalse()
    begin
        // Probe codeunit 69900, BC 29.0.54011.55616.
        Check(Bytes(Read('<?xml version="1.0" encoding="UTF-8"?>' + Cr() + Lf() + '<a>' + Cr() + Lf() + '  <b>1</b>' + Cr() + Lf() + '</a>' + Cr() + Lf(), 'StreamPreserveFalse')), 'EFBBBF3C3F786D6C2076657273696F6E3D22312E302220656E636F64696E673D225554462D38223F3E0D0A0D0A3C613E0D0A20203C623E313C2F623E0D0A3C2F613E0D0A');
    end;

    [Test]
    procedure SpaceBothSides_Text()
    begin
        // Probe codeunit 69900, BC 29.0.54011.55616.
        Check(Bytes(Read('<?xml version="1.0" encoding="UTF-8"?> <a><b>1</b></a> ', 'Text')), 'EFBBBF3C3F786D6C2076657273696F6E3D22312E302220656E636F64696E673D225554462D38223F3E0D0A203C613E0D0A20203C623E313C2F623E0D0A3C2F613E20');
    end;

    [Test]
    procedure DeclarationWithoutEncoding_Stream()
    begin
        // Probe codeunit 69900, BC 29.0.54011.55616.
        Check(Bytes(Read('<?xml version="1.0"?>' + Lf() + '<a><b>1</b></a>' + Lf(), 'Stream')), 'EFBBBF3C3F786D6C2076657273696F6E3D22312E302220656E636F64696E673D227574662D38223F3E0D0A3C613E0D0A20203C623E313C2F623E0D0A3C2F613E0D0A');
    end;

    [Test]
    procedure NoDeclaration_TextPreserveTrue()
    begin
        // Probe codeunit 69900, BC 29.0.54011.55616.
        Check(Bytes(Read('<a><b>1</b></a>' + Lf(), 'TextPreserveTrue')), 'EFBBBF3C3F786D6C2076657273696F6E3D22312E302220656E636F64696E673D227574662D38223F3E0D0A3C613E0D0A20203C623E313C2F623E0D0A3C2F613E0D0A');
    end;

    [Test]
    procedure CommentBeforeRoot_Text()
    begin
        // Probe codeunit 69900, BC 29.0.54011.55616.
        Check(Bytes(Read('<?xml version="1.0" encoding="UTF-8"?>' + Lf() + '<!-- c -->' + Lf() + '<a><b>1</b></a>' + Lf(), 'Text')), 'EFBBBF3C3F786D6C2076657273696F6E3D22312E302220656E636F64696E673D225554462D38223F3E0D0A0D0A3C212D2D2063202D2D3E0D0A3C613E0D0A20203C623E313C2F623E0D0A3C2F613E0D0A');
    end;

    [Test]
    procedure WriteToText_SpaceAfterDeclaration()
    var
        AsText: Text;
    begin
        // Probe codeunit 69900 DeclUtf8SpaceBoth: the declaration ends its line before the space.
        Read('<?xml version="1.0" encoding="UTF-8"?> <a><b>1</b></a> ', 'Text').WriteTo(AsText);
        if AsText.Replace(Cr(), '\r').Replace(Lf(), '\n') <> '<?xml version="1.0" encoding="UTF-8"?>\r\n <a>\r\n  <b>1</b>\r\n</a> ' then
            Error('WriteTo(Text): %1', AsText);
    end;

    [Test]
    procedure Utf16Declaration_Text_Refused()
    var
        Doc: XmlDocument;
    begin
        Doc := Read('<?xml version="1.0" encoding="utf-16"?>' + Lf() + '<a><b>1</b></a>' + Lf(), 'Text');
        Bytes(Doc);
    end;

    [Test]
    procedure CommentAfterRoot_Refused()
    var
        Doc: XmlDocument;
    begin
        Doc := Read('<?xml version="1.0" encoding="UTF-8"?>' + Lf() + '<a><b>1</b></a>' + Lf() + '<!-- c -->', 'Text');
        Bytes(Doc);
    end;

    [Test]
    procedure ProcessingInstructionBeforeRoot_Refused()
    var
        Doc: XmlDocument;
    begin
        Doc := Read('<?xml version="1.0" encoding="UTF-8"?>' + Lf() + '<?pi x?>' + Lf() + '<a><b>1</b></a>', 'Text');
        Bytes(Doc);
    end;

    [Test]
    procedure WriteOptionsWithOuterWhitespace_Refused()
    var
        Buffer: Record "Xml Outer Neighbor Buffer" temporary;
        Options: XmlWriteOptions;
        OutS: OutStream;
    begin
        Options.PreserveWhitespace(true);
        Buffer.Data.CreateOutStream(OutS);
        Read('<?xml version="1.0" encoding="UTF-8"?>' + Lf() + '<a><b>1</b></a>', 'Text').WriteTo(Options, OutS);
    end;

    [Test]
    procedure BuiltInCodeWithOuterWhitespace_Refused()
    var
        Doc: XmlDocument;
    begin
        Doc := XmlDocument.Create();
        Doc.SetDeclaration(XmlDeclaration.Create('1.0', 'UTF-8', 'yes'));
        Doc.Add(XmlText.Create(' '));
        Doc.Add(XmlElement.Create('a'));
        Bytes(Doc);
    end;

    local procedure Read(Xml: Text; How: Text) Doc: XmlDocument
    var
        Options: XmlReadOptions;
        Buffer: Record "Xml Outer Neighbor Buffer" temporary;
        OutS: OutStream;
        InS: InStream;
    begin
        if How.EndsWith('PreserveTrue') then
            Options.PreserveWhitespace := true;
        if How.EndsWith('PreserveFalse') then
            Options.PreserveWhitespace := false;
        if How.StartsWith('Text') then begin
            if How = 'Text' then
                XmlDocument.ReadFrom(Xml, Doc)
            else
                XmlDocument.ReadFrom(Xml, Options, Doc);
            exit;
        end;
        Buffer.Data.CreateOutStream(OutS, TextEncoding::UTF8);
        OutS.WriteText(Xml);
        Buffer.Data.CreateInStream(InS, TextEncoding::UTF8);
        if How = 'Stream' then
            XmlDocument.ReadFrom(InS, Doc)
        else
            XmlDocument.ReadFrom(InS, Options, Doc);
    end;

    local procedure Bytes(Doc: XmlDocument) Hex: Text
    var
        Buffer: Record "Xml Outer Neighbor Buffer" temporary;
        OutS: OutStream;
        InS: InStream;
        B: Byte;
    begin
        Buffer.Data.CreateOutStream(OutS);
        Doc.WriteTo(OutS);
        Buffer.Data.CreateInStream(InS);
        while not InS.EOS() do begin
            InS.Read(B);
            Hex += CopyStr('0123456789ABCDEF', B div 16 + 1, 1) + CopyStr('0123456789ABCDEF', B mod 16 + 1, 1);
        end;
    end;

    local procedure Check(Actual: Text; Expected: Text)
    begin
        if Actual <> Expected then
            Error('WriteTo(OutStream) wrote %1, BC writes %2', Actual, Expected);
    end;

    local procedure Lf(): Text
    var
        C: Char;
    begin
        C := 10;
        exit(Format(C));
    end;

    local procedure Cr(): Text
    var
        C: Char;
    begin
        C := 13;
        exit(Format(C));
    end;
}

table 50300 "Xml Outer Neighbor Buffer"
{
    TableType = Temporary;

    fields
    {
        field(1; Id; Integer) { }
        field(2; Data; Blob) { }
    }
    keys
    {
        key(PK; Id) { Clustered = true; }
    }
}
