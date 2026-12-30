//! From `records`.

use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::state::*;
use crate::c::dispatch::*;

record! {
    /// `GString`.
    GString, GStringFields: 16 {
        length: i32 = 0,
        s: Ptr<i8> = 8,
    }
}

record! {
    /// `XRef`.
    XRef, XRefFields: 2104 {
        str: Ptr<BaseStream> = 0,
        start: i64 = 8,
        entries: Ptr<XRefEntry> = 16,
        size: i32 = 24,
        last: i32 = 28,
        rootNum: i32 = 32,
        rootGen: i32 = 36,
        ok: i32 = 40,
        errCode: i32 = 44,
        repaired: i32 = 48,
        trailerDict: Object = 56,
        lastXRefPos: i64 = 72,
        lastStartxrefPos: i64 = 80,
        xrefTablePos: Ptr<i64> = 88,
        xrefTablePosLen: i32 = 96,
        streamEnds: Ptr<i64> = 104,
        streamEndsLen: i32 = 112,
        objStrs: Ptr<ObjectStream> = 120,
        objStrCacheLength: i32 = 1144,
        objStrLastUse: u32 = 1148,
        objStrTime: u32 = 1660,
        encrypted: i32 = 1664,
        permFlags: i32 = 1668,
        ownerPasswordOk: i32 = 1672,
        fileKey: u8 = 1676,
        keyLength: i32 = 1708,
        encVersion: i32 = 1712,
        encAlgorithm: u32 = 1716,
        cache: XRefCacheEntry = 1720,
    }
}

record! {
    /// `Array`.
    Array, ArrayFields: 32 {
        xref: Ptr<XRef> = 0,
        elems: Ptr<Object> = 8,
        size: i32 = 16,
        length: i32 = 20,
        ref_: i64 = 24,
    }
}

record! {
    /// `Dict`.
    Dict, DictFields: 40 {
        xref: Ptr<XRef> = 0,
        entries: Ptr<DictEntry> = 8,
        hashTab: Ptr<Ptr<DictEntry>> = 16,
        size: i32 = 24,
        length: i32 = 28,
        ref_: i64 = 32,
    }
}

record! {
    /// `Stream`.
    Stream, StreamFields: 4 {
        class: i32 = 0,
    }
}

record! {
    /// `Ref`.
    Ref, RefFields: 8 {
        num: i32 = 0,
        gen_: i32 = 4,
    }
}

record! {
    /// `Object`.
    Object, ObjectFields: 16 {
        type_: u32 = 0,
        either: ObjectEither = 8,
    }
}

record! {
    /// `Object_either`, of which one field is in use at a time.
    ObjectEither, ObjectEitherFields: 8 {
        booln: i32 = 0,
        intg: i32 = 0,
        real: f64 = 0,
        string: Ptr<GString> = 0,
        name: Ptr<i8> = 0,
        array: Ptr<Array> = 0,
        dict: Ptr<Dict> = 0,
        stream: Ptr<Stream> = 0,
        ref_: Ref = 0,
        cmd: Ptr<i8> = 0,
    }
}

record! {
    /// `DictEntry`.
    DictEntry, DictEntryFields: 32 {
        key: Ptr<i8> = 0,
        val: Object = 8,
        next: Ptr<DictEntry> = 24,
    }
}

record! {
    /// `BaseStream`.
    BaseStream, BaseStreamFields: 24 {
        base: Stream = 0,
        dict: Object = 8,
    }
}

record! {
    /// `SharedFile`.
    SharedFile, SharedFileFields: 16 {
        f: Ptr<IoFile> = 0,
        refCnt: i32 = 8,
    }
}

record! {
    /// `FilterStream`.
    FilterStream, FilterStreamFields: 16 {
        base: Stream = 0,
        str: Ptr<Stream> = 8,
    }
}

record! {
    /// `StreamPredictor`.
    StreamPredictor, StreamPredictorFields: 56 {
        str: Ptr<Stream> = 0,
        predictor: i32 = 8,
        width: i32 = 12,
        nComps: i32 = 16,
        nBits: i32 = 20,
        nVals: i32 = 24,
        pixBytes: i32 = 28,
        rowBytes: i32 = 32,
        predLine: Ptr<u8> = 40,
        predIdx: i32 = 48,
        ok: i32 = 52,
    }
}

record! {
    /// `FileStream`.
    FileStream, FileStreamFields: 336 {
        base: BaseStream = 0,
        f: Ptr<SharedFile> = 24,
        start: i64 = 32,
        limited: i32 = 40,
        length: i64 = 48,
        buf: i8 = 56,
        bufPtr: Ptr<i8> = 312,
        bufEnd: Ptr<i8> = 320,
        bufPos: i64 = 328,
    }
}

record! {
    /// `MemStream`.
    MemStream, MemStreamFields: 64 {
        base: BaseStream = 0,
        buf: Ptr<i8> = 24,
        start: u32 = 32,
        length: u32 = 36,
        bufEnd: Ptr<i8> = 40,
        bufPtr: Ptr<i8> = 48,
        needFree: i32 = 56,
    }
}

record! {
    /// `EmbedStream`.
    EmbedStream, EmbedStreamFields: 48 {
        base: BaseStream = 0,
        str: Ptr<Stream> = 24,
        limited: i32 = 32,
        length: i64 = 40,
    }
}

record! {
    /// `ASCIIHexStream`.
    ASCIIHexStream, ASCIIHexStreamFields: 24 {
        base: FilterStream = 0,
        buf: i32 = 16,
        eof: i32 = 20,
    }
}

record! {
    /// `ASCII85Stream`.
    ASCII85Stream, ASCII85StreamFields: 64 {
        base: FilterStream = 0,
        c: i32 = 16,
        b: i32 = 36,
        index: i32 = 52,
        n: i32 = 56,
        eof: i32 = 60,
    }
}

record! {
    /// `LZWStream`.
    LZWStream, LZWStreamFields: 53352 {
        base: FilterStream = 0,
        pred: Ptr<StreamPredictor> = 16,
        early: i32 = 24,
        eof: i32 = 28,
        inputBuf: i32 = 32,
        inputBits: i32 = 36,
        table: LZWStreamTable = 40,
        nextCode: i32 = 49204,
        nextBits: i32 = 49208,
        prevCode: i32 = 49212,
        newChar: i32 = 49216,
        seqBuf: u8 = 49220,
        seqLength: i32 = 53320,
        seqIndex: i32 = 53324,
        first: i32 = 53328,
        checkForDecompressionBombs: i32 = 53332,
        totalIn: u64 = 53336,
        totalOut: u64 = 53344,
    }
}

record! {
    /// `LZWStream_table`.
    LZWStreamTable, LZWStreamTableFields: 12 {
        length: i32 = 0,
        head: i32 = 4,
        tail: u8 = 8,
    }
}

record! {
    /// `RunLengthStream`.
    RunLengthStream, RunLengthStreamFields: 168 {
        base: FilterStream = 0,
        buf: i8 = 16,
        bufPtr: Ptr<i8> = 144,
        bufEnd: Ptr<i8> = 152,
        eof: i32 = 160,
    }
}

record! {
    /// `CCITTFaxStream`.
    CCITTFaxStream, CCITTFaxStreamFields: 104 {
        base: FilterStream = 0,
        encoding: i32 = 16,
        endOfLine: i32 = 20,
        byteAlign: i32 = 24,
        columns: i32 = 28,
        rows: i32 = 32,
        endOfBlock: i32 = 36,
        black: i32 = 40,
        blackXOR: i32 = 44,
        eof: i32 = 48,
        nextLine2D: i32 = 52,
        row: i32 = 56,
        inputBuf: u32 = 60,
        inputBits: i32 = 64,
        codingLine: Ptr<i32> = 72,
        refLine: Ptr<i32> = 80,
        nextCol: i32 = 88,
        a0i: i32 = 92,
        err: i32 = 96,
        nErrors: i32 = 100,
    }
}

record! {
    /// `DCTCompInfo`.
    DCTCompInfo, DCTCompInfoFields: 20 {
        id: i32 = 0,
        hSample: i32 = 4,
        vSample: i32 = 8,
        quantTable: i32 = 12,
        prevDC: i32 = 16,
    }
}

record! {
    /// `DCTScanInfo`.
    DCTScanInfo, DCTScanInfoFields: 68 {
        comp: i32 = 0,
        numComps: i32 = 16,
        dcHuffTable: i32 = 20,
        acHuffTable: i32 = 36,
        firstCoeff: i32 = 52,
        lastCoeff: i32 = 56,
        ah: i32 = 60,
        al: i32 = 64,
    }
}

record! {
    /// `DCTHuffTable`.
    DCTHuffTable, DCTHuffTableFields: 342 {
        firstSym: u8 = 0,
        firstCode: u16 = 18,
        numCodes: u16 = 52,
        sym: u8 = 86,
    }
}

record! {
    /// `DCTStream`.
    DCTStream, DCTStreamFields: 3568 {
        base: FilterStream = 0,
        prepared: i32 = 16,
        progressive: i32 = 20,
        interleaved: i32 = 24,
        width: i32 = 28,
        height: i32 = 32,
        mcuWidth: i32 = 36,
        mcuHeight: i32 = 40,
        bufWidth: i32 = 44,
        bufHeight: i32 = 48,
        compInfo: DCTCompInfo = 52,
        scanInfo: DCTScanInfo = 132,
        numComps: i32 = 200,
        colorXform: i32 = 204,
        gotJFIFMarker: i32 = 208,
        gotAdobeMarker: i32 = 212,
        restartInterval: i32 = 216,
        quantTables: [u16; 64] = 220,
        numQuantTables: i32 = 732,
        dcHuffTables: DCTHuffTable = 736,
        acHuffTables: DCTHuffTable = 2104,
        numDCHuffTables: i32 = 3472,
        numACHuffTables: i32 = 3476,
        rowBuf: Ptr<u8> = 3480,
        rowBufPtr: Ptr<u8> = 3488,
        rowBufEnd: Ptr<u8> = 3496,
        frameBuf: Ptr<i32> = 3504,
        comp: i32 = 3536,
        x: i32 = 3540,
        y: i32 = 3544,
        restartCtr: i32 = 3548,
        restartMarker: i32 = 3552,
        eobRun: i32 = 3556,
        inputBuf: i32 = 3560,
        inputBits: i32 = 3564,
    }
}

record! {
    /// `FlateCode`.
    FlateCode, FlateCodeFields: 4 {
        len: u16 = 0,
        val: u16 = 2,
    }
}

record! {
    /// `FlateHuffmanTab`.
    FlateHuffmanTab, FlateHuffmanTabFields: 16 {
        codes: Ptr<FlateCode> = 0,
        maxLen: i32 = 8,
    }
}

record! {
    /// `FlateDecode`.
    FlateDecode, FlateDecodeFields: 8 {
        bits: i32 = 0,
        first: i32 = 4,
    }
}

record! {
    /// `FlateStream`.
    FlateStream, FlateStreamFields: 34152 {
        base: FilterStream = 0,
        pred: Ptr<StreamPredictor> = 16,
        buf: u8 = 24,
        index: i32 = 32792,
        remain: i32 = 32796,
        codeBuf: i32 = 32800,
        codeSize: i32 = 32804,
        codeLengths: i32 = 32808,
        litCodeTab: FlateHuffmanTab = 34080,
        distCodeTab: FlateHuffmanTab = 34096,
        compressedBlock: i32 = 34112,
        blockLen: i32 = 34116,
        endOfBlock: i32 = 34120,
        eof: i32 = 34124,
        checkForDecompressionBombs: i32 = 34128,
        totalIn: u64 = 34136,
        totalOut: u64 = 34144,
    }
}

record! {
    /// `EOFStream`.
    EOFStream, EOFStreamFields: 16 {
        base: FilterStream = 0,
    }
}

record! {
    /// `BufStream`.
    BufStream, BufStreamFields: 32 {
        base: FilterStream = 0,
        buf: Ptr<i32> = 16,
        bufSize: i32 = 24,
    }
}

record! {
    /// `Parser`.
    Parser, ParserFields: 64 {
        xref: Ptr<XRef> = 0,
        lexer: Ptr<Lexer> = 8,
        allowStreams: i32 = 16,
        buf1: Object = 24,
        buf2: Object = 40,
        inlineImg: i32 = 56,
    }
}

record! {
    /// `ObjectStream`.
    ObjectStream, ObjectStreamFields: 32 {
        objStrNum: i32 = 0,
        nObjects: i32 = 4,
        objs: Ptr<Object> = 8,
        objNums: Ptr<i32> = 16,
        ok: i32 = 24,
    }
}

record! {
    /// `XRefPosSet`.
    XRefPosSet, XRefPosSetFields: 16 {
        tab: Ptr<i64> = 0,
        size: i32 = 8,
        len: i32 = 12,
    }
}

record! {
    /// `XRefEntry`.
    XRefEntry, XRefEntryFields: 16 {
        offset: i64 = 0,
        gen_: i32 = 8,
        type_: u32 = 12,
    }
}

record! {
    /// `XRefCacheEntry`.
    XRefCacheEntry, XRefCacheEntryFields: 24 {
        num: i32 = 0,
        gen_: i32 = 4,
        obj: Object = 8,
    }
}

record! {
    /// `GList`.
    GList, GListFields: 24 {
        data: Ptr<Ptr<Void>> = 0,
        size: i32 = 8,
        length: i32 = 12,
        inc: i32 = 16,
    }
}

record! {
    /// `PDFDoc`.
    PDFDoc, PDFDocFields: 80 {
        fileName: Ptr<GString> = 0,
        file: Ptr<IoFile> = 8,
        str: Ptr<BaseStream> = 16,
        core: Ptr<PDFCore> = 24,
        pdfVersion: f64 = 32,
        xref: Ptr<XRef> = 40,
        catalog: Ptr<Catalog> = 48,
        outline: Ptr<Outline> = 56,
        optContent: Ptr<OptionalContent> = 64,
        ok: i32 = 72,
        errCode: i32 = 76,
    }
}

record! {
    /// `Page`.
    Page, PageFields: 88 {
        doc: Ptr<PDFDoc> = 0,
        xref: Ptr<XRef> = 8,
        num: i32 = 16,
        attrs: Ptr<PageAttrs> = 24,
        annots: Object = 32,
        contents: Object = 48,
        thumbnail: Object = 64,
        ok: i32 = 80,
    }
}

record! {
    /// `PageAttrs`.
    PageAttrs, PageAttrsFields: 296 {
        mediaBox: PDFRectangle = 0,
        cropBox: PDFRectangle = 32,
        haveCropBox: i32 = 64,
        bleedBox: PDFRectangle = 72,
        trimBox: PDFRectangle = 104,
        artBox: PDFRectangle = 136,
        rotate: i32 = 168,
        lastModified: Object = 176,
        boxColorInfo: Object = 192,
        group: Object = 208,
        metadata: Object = 224,
        pieceInfo: Object = 240,
        separationInfo: Object = 256,
        userUnit: f64 = 272,
        resources: Object = 280,
    }
}

record! {
    /// `LinkDest`.
    LinkDest, LinkDestFields: 72 {
        kind: u32 = 0,
        pageIsRef: i32 = 4,
        either: LinkDestEither = 8,
        left: f64 = 16,
        bottom: f64 = 24,
        right: f64 = 32,
        top: f64 = 40,
        zoom: f64 = 48,
        changeLeft: i32 = 56,
        changeTop: i32 = 60,
        changeZoom: i32 = 64,
        ok: i32 = 68,
    }
}

record! {
    /// `PageTreeNode`.
    PageTreeNode, PageTreeNodeFields: 40 {
        ref_: Ref = 0,
        count: i32 = 8,
        parent: Ptr<PageTreeNode> = 16,
        kids: Ptr<GList> = 24,
        attrs: Ptr<PageAttrs> = 32,
    }
}

record! {
    /// `PageLabelNode`.
    PageLabelNode, PageLabelNodeFields: 24 {
        firstPage: i32 = 0,
        lastPage: i32 = 4,
        prefix: Ptr<TextString> = 8,
        start: i32 = 16,
        style: i8 = 20,
    }
}

record! {
    /// `AcroForm`.
    AcroForm, AcroFormFields: 64 {
        doc: Ptr<PDFDoc> = 0,
        acroFormObj: Object = 8,
        needAppearances: i32 = 24,
        annotPages: Ptr<GList> = 32,
        fields: Ptr<GList> = 40,
        xfaScanner: Ptr<XFAScanner> = 48,
        isStaticXFA: i32 = 56,
    }
}

record! {
    /// `TextString`.
    TextString, TextStringFields: 16 {
        u: Ptr<u32> = 0,
        len: i32 = 8,
        size: i32 = 12,
    }
}

record! {
    /// `Catalog`.
    Catalog, CatalogFields: 224 {
        doc: Ptr<PDFDoc> = 0,
        xref: Ptr<XRef> = 8,
        pageTree: Ptr<PageTreeNode> = 16,
        pages: Ptr<Ptr<Page>> = 24,
        pageRefs: Ptr<Ref> = 32,
        numPages: i32 = 40,
        dests: Object = 48,
        nameTree: Object = 64,
        baseURI: Ptr<GString> = 80,
        metadata: Object = 88,
        structTreeRoot: Object = 104,
        outline: Object = 120,
        acroForm: Object = 136,
        needsRendering: i32 = 152,
        form: Ptr<AcroForm> = 160,
        ocProperties: Object = 168,
        embeddedFiles: Ptr<GList> = 184,
        pageLabels: Ptr<GList> = 192,
        viewerPrefs: Object = 200,
        ok: i32 = 216,
    }
}

record! {
    /// `LinkAction`.
    LinkAction, LinkActionFields: 4 {
        class: i32 = 0,
    }
}

record! {
    /// `LinkDest_either`, of which one field is in use at a time.
    LinkDestEither, LinkDestEitherFields: 8 {
        pageRef: Ref = 0,
        pageNum: i32 = 0,
    }
}

record! {
    /// `LinkGoTo`.
    LinkGoTo, LinkGoToFields: 24 {
        base: LinkAction = 0,
        dest: Ptr<LinkDest> = 8,
        namedDest: Ptr<GString> = 16,
    }
}

record! {
    /// `LinkGoToR`.
    LinkGoToR, LinkGoToRFields: 32 {
        base: LinkAction = 0,
        fileName: Ptr<GString> = 8,
        dest: Ptr<LinkDest> = 16,
        namedDest: Ptr<GString> = 24,
    }
}

record! {
    /// `LinkLaunch`.
    LinkLaunch, LinkLaunchFields: 24 {
        base: LinkAction = 0,
        fileName: Ptr<GString> = 8,
        params: Ptr<GString> = 16,
    }
}

record! {
    /// `LinkURI`.
    LinkURI, LinkURIFields: 16 {
        base: LinkAction = 0,
        uri: Ptr<GString> = 8,
    }
}

record! {
    /// `LinkNamed`.
    LinkNamed, LinkNamedFields: 16 {
        base: LinkAction = 0,
        name: Ptr<GString> = 8,
    }
}

record! {
    /// `LinkMovie`.
    LinkMovie, LinkMovieFields: 24 {
        base: LinkAction = 0,
        annotRef: Ref = 4,
        title: Ptr<GString> = 16,
    }
}

record! {
    /// `LinkJavaScript`.
    LinkJavaScript, LinkJavaScriptFields: 16 {
        base: LinkAction = 0,
        js: Ptr<GString> = 8,
    }
}

record! {
    /// `LinkSubmitForm`.
    LinkSubmitForm, LinkSubmitFormFields: 40 {
        base: LinkAction = 0,
        url: Ptr<GString> = 8,
        fields: Object = 16,
        flags: i32 = 32,
    }
}

record! {
    /// `LinkHide`.
    LinkHide, LinkHideFields: 32 {
        base: LinkAction = 0,
        fields: Object = 8,
        hideFlag: i32 = 24,
    }
}

record! {
    /// `LinkUnknown`.
    LinkUnknown, LinkUnknownFields: 16 {
        base: LinkAction = 0,
        action: Ptr<GString> = 8,
    }
}

record! {
    /// `Link`.
    Link, LinkFields: 48 {
        x1: f64 = 0,
        y1: f64 = 8,
        x2: f64 = 16,
        y2: f64 = 24,
        action: Ptr<LinkAction> = 32,
        ok: i32 = 40,
    }
}

record! {
    /// `Links`.
    Links, LinksFields: 16 {
        links: Ptr<Ptr<Link>> = 0,
        numLinks: i32 = 8,
    }
}

record! {
    /// `PDFRectangle`.
    PDFRectangle, PDFRectangleFields: 32 {
        x1: f64 = 0,
        y1: f64 = 8,
        x2: f64 = 16,
        y2: f64 = 24,
    }
}

record! {
    /// `GHash`.
    GHash, GHashFields: 24 {
        deleteKeys: i32 = 0,
        size: i32 = 4,
        len: i32 = 8,
        tab: Ptr<Ptr<GHashBucket>> = 16,
    }
}

record! {
    /// `CMap`.
    CMap, CMapFields: 40 {
        collection: Ptr<GString> = 0,
        cMapName: Ptr<GString> = 8,
        isIdent: i32 = 16,
        wMode: i32 = 20,
        vector: Ptr<CMapVectorEntry> = 24,
        refCnt: i32 = 32,
    }
}

record! {
    /// `CharCodeToUnicode`.
    CharCodeToUnicode, CharCodeToUnicodeFields: 48 {
        tag: Ptr<GString> = 0,
        map: Ptr<u32> = 8,
        mapLen: u32 = 16,
        sMap: Ptr<CharCodeToUnicodeString> = 24,
        sMapLen: i32 = 32,
        sMapSize: i32 = 36,
        refCnt: i32 = 40,
    }
}

record! {
    /// `FoFiTrueType`.
    FoFiTrueType, FoFiTrueTypeFields: 120 {
        base: FoFiBase = 0,
        tables: Ptr<TrueTypeTable> = 32,
        nTables: i32 = 40,
        cmaps: Ptr<TrueTypeCmap> = 48,
        nCmaps: i32 = 56,
        nGlyphs: i32 = 60,
        locaFmt: i32 = 64,
        bbox: i32 = 68,
        nameToGID: Ptr<GHash> = 88,
        openTypeCFF: i32 = 96,
        headlessCFF: i32 = 100,
        isDfont: i32 = 104,
        isTTC: i32 = 108,
        parsedOk: i32 = 112,
    }
}

record! {
    /// `FoFiType1C`.
    FoFiType1C, FoFiType1CFields: 1192 {
        base: FoFiBase = 0,
        name: Ptr<GString> = 32,
        encoding: Ptr<Ptr<i8>> = 40,
        nameIdx: Type1CIndex = 48,
        topDictIdx: Type1CIndex = 68,
        stringIdx: Type1CIndex = 88,
        gsubrIdx: Type1CIndex = 108,
        charStringsIdx: Type1CIndex = 128,
        topDict: Type1CTopDict = 152,
        privateDicts: Ptr<Type1CPrivateDict> = 352,
        nGlyphs: i32 = 360,
        nFDs: i32 = 364,
        fdSelect: Ptr<u8> = 368,
        charset: Ptr<u16> = 376,
        gsubrBias: i32 = 384,
        parsedOk: i32 = 388,
        ops: Type1COp = 392,
        nOps: i32 = 1176,
        nHints: i32 = 1180,
        firstOp: i32 = 1184,
        openPath: i32 = 1188,
    }
}

record! {
    /// `GfxFontCIDWidths`.
    GfxFontCIDWidths, GfxFontCIDWidthsFields: 56 {
        defWidth: f64 = 0,
        defHeight: f64 = 8,
        defVY: f64 = 16,
        exceps: Ptr<GfxFontCIDWidthExcep> = 24,
        nExceps: i32 = 32,
        excepsV: Ptr<GfxFontCIDWidthExcepV> = 40,
        nExcepsV: i32 = 48,
    }
}

record! {
    /// `Base14FontMapEntry`.
    Base14FontMapEntry, Base14FontMapEntryFields: 16 {
        altName: Ptr<i8> = 0,
        base14Name: Ptr<i8> = 8,
    }
}

record! {
    /// `GfxFontCIDWidthExcep`.
    GfxFontCIDWidthExcep, GfxFontCIDWidthExcepFields: 16 {
        first: u32 = 0,
        last: u32 = 4,
        width: f64 = 8,
    }
}

record! {
    /// `GfxFontCIDWidthExcepV`.
    GfxFontCIDWidthExcepV, GfxFontCIDWidthExcepVFields: 32 {
        first: u32 = 0,
        last: u32 = 4,
        height: f64 = 8,
        vx: f64 = 16,
        vy: f64 = 24,
    }
}

record! {
    /// `GfxFont`.
    GfxFont, GfxFontFields: 176 {
        class: i32 = 0,
        tag: Ptr<GString> = 8,
        id: Ref = 16,
        name: Ptr<GString> = 24,
        type_: u32 = 32,
        flags: i32 = 36,
        embFontName: Ptr<GString> = 40,
        embFontID: Ref = 48,
        fontMat: f64 = 56,
        fontBBox: f64 = 104,
        missingWidth: f64 = 136,
        ascent: f64 = 144,
        descent: f64 = 152,
        declaredAscent: f64 = 160,
        hasToUnicode: i32 = 168,
        ok: i32 = 172,
    }
}

record! {
    /// `Gfx8BitFont`.
    Gfx8BitFont, Gfx8BitFontFields: 4592 {
        base: GfxFont = 0,
        base14: Ptr<Base14FontMapEntry> = 176,
        enc: Ptr<i8> = 184,
        encFree: i8 = 2232,
        ctu: Ptr<CharCodeToUnicode> = 2488,
        hasEncoding: i32 = 2496,
        usesMacRomanEnc: i32 = 2500,
        baseEncFromFontFile: i32 = 2504,
        usedNumericHeuristic: i32 = 2508,
        widths: f64 = 2512,
        charProcs: Object = 4560,
        resources: Object = 4576,
    }
}

record! {
    /// `GfxCIDFont`.
    GfxCIDFont, GfxCIDFontFields: 288 {
        base: GfxFont = 0,
        collection: Ptr<GString> = 176,
        cMap: Ptr<CMap> = 184,
        ctu: Ptr<CharCodeToUnicode> = 192,
        ctuUsesCharCode: i32 = 200,
        widths: GfxFontCIDWidths = 208,
        cidToGID: Ptr<i32> = 264,
        cidToGIDLen: i32 = 272,
        hasKnownCollection: i32 = 276,
        hasIdentityCIDToGID: i32 = 280,
        identityEnc: i32 = 284,
    }
}

record! {
    /// `Outline`.
    Outline, OutlineFields: 8 {
        items: Ptr<GList> = 0,
    }
}

record! {
    /// `OutlineItem`.
    OutlineItem, OutlineItemFields: 112 {
        xref: Ptr<XRef> = 0,
        title: Ptr<TextString> = 8,
        action: Ptr<LinkAction> = 16,
        itemRef: Object = 24,
        firstRef: Object = 40,
        lastRef: Object = 56,
        nextRef: Object = 72,
        startsOpen: i32 = 88,
        pageNum: i32 = 92,
        kids: Ptr<GList> = 96,
        parent: Ptr<OutlineItem> = 104,
    }
}

record! {
    /// `OptionalContent`.
    OptionalContent, OptionalContentFields: 24 {
        xref: Ptr<XRef> = 0,
        ocgs: Ptr<GList> = 8,
        display: Ptr<OCDisplayNode> = 16,
    }
}

record! {
    /// `PDFCore`.
    PDFCore, PDFCoreFields: 1064 {
        class: i32 = 0,
        doc: Ptr<PDFDoc> = 8,
        linksPage: i32 = 16,
        links: Ptr<Links> = 24,
        annotsPage: i32 = 32,
        annots: Ptr<Annots> = 40,
        textPage: i32 = 48,
        textDPI: f64 = 56,
        textRotate: i32 = 64,
        textOutCtrl: TextOutputControl = 72,
        text: Ptr<TextPage> = 168,
        state: Ptr<DisplayState> = 176,
        tileMap: Ptr<TileMap> = 184,
        tileCache: Ptr<TileCache> = 192,
        tileCompositor: Ptr<TileCompositor> = 200,
        bitmapFinished: i32 = 208,
        selectMode: u32 = 212,
        selectPage: i32 = 216,
        selectStartX: i32 = 220,
        selectStartY: i32 = 224,
        selectStartPos: TextPosition = 228,
        history: PDFHistory = 248,
        historyCur: i32 = 1048,
        historyBLen: i32 = 1052,
        historyFLen: i32 = 1056,
    }
}

record! {
    /// `NameToCharCode`.
    NameToCharCode, NameToCharCodeFields: 16 {
        tab: Ptr<NameToCharCodeEntry> = 0,
        size: i32 = 8,
        len: i32 = 12,
    }
}

record! {
    /// `CharCodeToUnicodeCache`.
    CharCodeToUnicodeCache, CharCodeToUnicodeCacheFields: 16 {
        cache: Ptr<Ptr<CharCodeToUnicode>> = 0,
        size: i32 = 8,
    }
}

record! {
    /// `UnicodeMap`.
    UnicodeMap, UnicodeMapFields: 48 {
        encodingName: Ptr<GString> = 0,
        kind: u32 = 8,
        unicodeOut: i32 = 12,
        either: UnicodeMapEither = 16,
        len: i32 = 24,
        eMaps: Ptr<UnicodeMapExt> = 32,
        eMapsLen: i32 = 40,
        refCnt: i32 = 44,
    }
}

record! {
    /// `UnicodeMapCache`.
    UnicodeMapCache, UnicodeMapCacheFields: 32 {
        cache: Ptr<UnicodeMap> = 0,
    }
}

record! {
    /// `UnicodeRemapping`.
    UnicodeRemapping, UnicodeRemappingFields: 1040 {
        page0: u32 = 0,
        sMap: Ptr<UnicodeRemappingString> = 1024,
        sMapLen: i32 = 1032,
        sMapSize: i32 = 1036,
    }
}

record! {
    /// `CMapCache`.
    CMapCache, CMapCacheFields: 32 {
        cache: Ptr<CMap> = 0,
    }
}

record! {
    /// `GlobalParams`.
    GlobalParams, GlobalParamsFields: 632 {
        macRomanReverseMap: Ptr<NameToCharCode> = 0,
        baseDir: Ptr<GString> = 8,
        configFileVars: Ptr<GHash> = 16,
        nameToUnicode: Ptr<NameToCharCode> = 24,
        cidToUnicodes: Ptr<GHash> = 32,
        unicodeToUnicodes: Ptr<GHash> = 40,
        residentUnicodeMaps: Ptr<GHash> = 48,
        unicodeMaps: Ptr<GHash> = 56,
        cMapDirs: Ptr<GHash> = 64,
        toUnicodeDirs: Ptr<GList> = 72,
        unicodeRemapping: Ptr<UnicodeRemapping> = 80,
        fontFiles: Ptr<GHash> = 88,
        fontDirs: Ptr<GList> = 96,
        ccFontFiles: Ptr<GHash> = 104,
        base14SysFonts: Ptr<GHash> = 112,
        sysFonts: Ptr<SysFontList> = 120,
        psPaperWidth: i32 = 128,
        psPaperHeight: i32 = 132,
        psImageableLLX: i32 = 136,
        psImageableLLY: i32 = 140,
        psImageableURX: i32 = 144,
        psImageableURY: i32 = 148,
        psCrop: i32 = 152,
        psUseCropBoxAsPage: i32 = 156,
        psExpandSmaller: i32 = 160,
        psShrinkLarger: i32 = 164,
        psCenter: i32 = 168,
        psDuplex: i32 = 172,
        psLevel: u32 = 176,
        psResidentFonts: Ptr<GHash> = 184,
        psResidentFonts16: Ptr<GList> = 192,
        psResidentFontsCC: Ptr<GList> = 200,
        psEmbedType1: i32 = 208,
        psEmbedTrueType: i32 = 212,
        psEmbedCIDPostScript: i32 = 216,
        psEmbedCIDTrueType: i32 = 220,
        psFontPassthrough: i32 = 224,
        psPreload: i32 = 228,
        psOPI: i32 = 232,
        psASCIIHex: i32 = 236,
        psLZW: i32 = 240,
        psUncompressPreloadedImages: i32 = 244,
        psMinLineWidth: f64 = 248,
        psRasterResolution: f64 = 256,
        psRasterMono: i32 = 264,
        psRasterSliceSize: i32 = 268,
        psAlwaysRasterize: i32 = 272,
        psNeverRasterize: i32 = 276,
        textEncoding: Ptr<GString> = 280,
        textEOL: u32 = 288,
        textPageBreaks: i32 = 292,
        textKeepTinyChars: i32 = 296,
        initialZoom: Ptr<GString> = 304,
        defaultFitZoom: i32 = 312,
        initialDisplayMode: Ptr<GString> = 320,
        initialToolbarState: i32 = 328,
        initialSidebarState: i32 = 332,
        initialSidebarWidth: i32 = 336,
        initialSelectMode: Ptr<GString> = 344,
        maxTileWidth: i32 = 352,
        maxTileHeight: i32 = 356,
        tileCacheSize: i32 = 360,
        workerThreads: i32 = 364,
        enableFreeType: i32 = 368,
        disableFreeTypeHinting: i32 = 372,
        antialias: i32 = 376,
        vectorAntialias: i32 = 380,
        imageMaskAntialias: i32 = 384,
        antialiasPrinting: i32 = 388,
        strokeAdjust: u32 = 392,
        screenType: u32 = 396,
        screenSize: i32 = 400,
        screenDotRadius: i32 = 404,
        screenGamma: f64 = 408,
        screenBlackThreshold: f64 = 416,
        screenWhiteThreshold: f64 = 424,
        minLineWidth: f64 = 432,
        enablePathSimplification: i32 = 440,
        drawAnnotations: i32 = 444,
        drawFormFields: i32 = 448,
        enableXFA: i32 = 452,
        overprintPreview: i32 = 456,
        paperColor: Ptr<GString> = 464,
        matteColor: Ptr<GString> = 472,
        fullScreenMatteColor: Ptr<GString> = 480,
        selectionColor: Ptr<GString> = 488,
        reverseVideoInvertImages: i32 = 496,
        launchCommand: Ptr<GString> = 504,
        movieCommand: Ptr<GString> = 512,
        defaultPrinter: Ptr<GString> = 520,
        mapNumericCharNames: i32 = 528,
        mapUnknownCharNames: i32 = 532,
        mapExtTrueTypeFontsViaUnicode: i32 = 536,
        useTrueTypeUnicodeMapping: i32 = 540,
        droppedFonts: Ptr<GHash> = 544,
        keyBindings: Ptr<GList> = 552,
        popupMenuCmds: Ptr<GList> = 560,
        tabStateFile: Ptr<GString> = 568,
        savePageNumbers: i32 = 576,
        printCommands: i32 = 580,
        printStatusInfo: i32 = 584,
        errQuiet: i32 = 588,
        debugLogFile: Ptr<GString> = 592,
        cidToUnicodeCache: Ptr<CharCodeToUnicodeCache> = 600,
        unicodeToUnicodeCache: Ptr<CharCodeToUnicodeCache> = 608,
        unicodeMapCache: Ptr<UnicodeMapCache> = 616,
        cMapCache: Ptr<CMapCache> = 624,
    }
}

record! {
    /// `SysFontList`.
    SysFontList, SysFontListFields: 8 {
        fonts: Ptr<GList> = 0,
    }
}

record! {
    /// `PSFontParam16`.
    PSFontParam16, PSFontParam16Fields: 32 {
        name: Ptr<GString> = 0,
        wMode: i32 = 8,
        psFontName: Ptr<GString> = 16,
        encoding: Ptr<GString> = 24,
    }
}

record! {
    /// `KeyBinding`.
    KeyBinding, KeyBindingFields: 24 {
        code: i32 = 0,
        mods: i32 = 4,
        context: i32 = 8,
        cmds: Ptr<GList> = 16,
    }
}

record! {
    /// `PopupMenuCmd`.
    PopupMenuCmd, PopupMenuCmdFields: 16 {
        label: Ptr<GString> = 0,
        cmds: Ptr<GList> = 8,
    }
}

record! {
    /// `PdfObject`.
    PdfObject, PdfObjectFields: 16 {
        iObject: Object = 0,
    }
}

record! {
    /// `InObj`.
    InObj, InObjFields: 48 {
        ref_: Ref = 0,
        type_: u32 = 8,
        next: Ptr<InObj> = 16,
        num: i32 = 24,
        fd: Ptr<FdEntry> = 32,
        enc_objnum: i32 = 40,
        written: i32 = 44,
    }
}

record! {
    /// `UsedEncoding`.
    UsedEncoding, UsedEncodingFields: 24 {
        enc_objnum: i32 = 0,
        font: Ptr<GfxFont> = 8,
        next: Ptr<UsedEncoding> = 16,
    }
}

record! {
    /// `PdfDocument`.
    PdfDocument, PdfDocumentFields: 48 {
        file_name: Ptr<i8> = 0,
        doc: Ptr<PDFDoc> = 8,
        xref: Ptr<XRef> = 16,
        inObjList: Ptr<InObj> = 24,
        occurences: i32 = 32,
        next: Ptr<PdfDocument> = 40,
    }
}

record! {
    /// `FoFiBase`.
    FoFiBase, FoFiBaseFields: 32 {
        class: i32 = 0,
        fileData: Ptr<u8> = 8,
        file: Ptr<u8> = 16,
        len: i32 = 24,
        freeFileData: i32 = 28,
    }
}

record! {
    /// `Reader`.
    Reader, ReaderFields: 4 {
        class: i32 = 0,
    }
}

record! {
    /// `StreamReader`.
    StreamReader, StreamReaderFields: 1064 {
        base: Reader = 0,
        getChar: Function = 8,
        data: Ptr<Void> = 16,
        streamPos: i32 = 24,
        buf: i8 = 28,
        bufPos: i32 = 1052,
        bufLen: i32 = 1056,
    }
}

record! {
    /// `GHashBucket`.
    GHashBucket, GHashBucketFields: 24 {
        key: Ptr<GString> = 0,
        val: GHashBucketVal = 8,
        next: Ptr<GHashBucket> = 16,
    }
}

record! {
    /// `GHashIter`.
    GHashIter, GHashIterFields: 16 {
        h: i32 = 0,
        p: Ptr<GHashBucket> = 8,
    }
}

record! {
    /// `Type1CIndex`.
    Type1CIndex, Type1CIndexFields: 20 {
        pos: i32 = 0,
        len: i32 = 4,
        offSize: i32 = 8,
        startPos: i32 = 12,
        endPos: i32 = 16,
    }
}

record! {
    /// `Type1CIndexVal`.
    Type1CIndexVal, Type1CIndexValFields: 8 {
        pos: i32 = 0,
        len: i32 = 4,
    }
}

record! {
    /// `Type1CTopDict`.
    Type1CTopDict, Type1CTopDictFields: 200 {
        firstOp: i32 = 0,
        versionSID: i32 = 4,
        noticeSID: i32 = 8,
        copyrightSID: i32 = 12,
        fullNameSID: i32 = 16,
        familyNameSID: i32 = 20,
        weightSID: i32 = 24,
        isFixedPitch: i32 = 28,
        italicAngle: f64 = 32,
        underlinePosition: f64 = 40,
        underlineThickness: f64 = 48,
        paintType: i32 = 56,
        charstringType: i32 = 60,
        fontMatrix: f64 = 64,
        hasFontMatrix: i32 = 112,
        uniqueID: i32 = 116,
        fontBBox: f64 = 120,
        strokeWidth: f64 = 152,
        charsetOffset: i32 = 160,
        encodingOffset: i32 = 164,
        charStringsOffset: i32 = 168,
        privateSize: i32 = 172,
        privateOffset: i32 = 176,
        registrySID: i32 = 180,
        orderingSID: i32 = 184,
        supplement: i32 = 188,
        fdArrayOffset: i32 = 192,
        fdSelectOffset: i32 = 196,
    }
}

record! {
    /// `Type1CPrivateDict`.
    Type1CPrivateDict, Type1CPrivateDictFields: 592 {
        fontMatrix: f64 = 0,
        hasFontMatrix: i32 = 48,
        blueValues: i32 = 52,
        nBlueValues: i32 = 108,
        otherBlues: i32 = 112,
        nOtherBlues: i32 = 152,
        familyBlues: i32 = 156,
        nFamilyBlues: i32 = 212,
        familyOtherBlues: i32 = 216,
        nFamilyOtherBlues: i32 = 256,
        blueScale: f64 = 264,
        blueShift: i32 = 272,
        blueFuzz: i32 = 276,
        stdHW: f64 = 280,
        hasStdHW: i32 = 288,
        stdVW: f64 = 296,
        hasStdVW: i32 = 304,
        stemSnapH: f64 = 312,
        nStemSnapH: i32 = 408,
        stemSnapV: f64 = 416,
        nStemSnapV: i32 = 512,
        forceBold: i32 = 516,
        hasForceBold: i32 = 520,
        forceBoldThreshold: f64 = 528,
        languageGroup: i32 = 536,
        expansionFactor: f64 = 544,
        initialRandomSeed: i32 = 552,
        subrsOffset: i32 = 556,
        defaultWidthX: f64 = 560,
        defaultWidthXInt: i32 = 568,
        nominalWidthX: f64 = 576,
        nominalWidthXInt: i32 = 584,
    }
}

record! {
    /// `Type1COp`.
    Type1COp, Type1COpFields: 16 {
        kind: u32 = 0,
        either: Type1COpEither = 8,
    }
}

record! {
    /// `Type1COp_either`, of which one field is in use at a time.
    Type1COpEither, Type1COpEitherFields: 8 {
        op: i32 = 0,
        intgr: i32 = 0,
        flt: f64 = 0,
        rat: Type1COpEitherRat = 0,
    }
}

record! {
    /// `Type1COp_either_rat`.
    Type1COpEitherRat, Type1COpEitherRatFields: 8 {
        num: i32 = 0,
        den: i32 = 4,
    }
}

record! {
    /// `TrueTypeTable`.
    TrueTypeTable, TrueTypeTableFields: 20 {
        tag: u32 = 0,
        checksum: u32 = 4,
        offset: i32 = 8,
        origOffset: i32 = 12,
        len: i32 = 16,
    }
}

record! {
    /// `TrueTypeCmap`.
    TrueTypeCmap, TrueTypeCmapFields: 20 {
        platform: i32 = 0,
        encoding: i32 = 4,
        offset: i32 = 8,
        len: i32 = 12,
        fmt: i32 = 16,
    }
}

record! {
    /// `FoFiType1`.
    FoFiType1, FoFiType1Fields: 104 {
        base: FoFiBase = 0,
        name: Ptr<i8> = 32,
        encoding: Ptr<Ptr<i8>> = 40,
        fontMatrix: f64 = 48,
        parsed: i32 = 96,
    }
}

record! {
    /// `GHashBucket_val`, of which one field is in use at a time.
    GHashBucketVal, GHashBucketValFields: 8 {
        p: Ptr<Void> = 0,
        i: i32 = 0,
    }
}

record! {
    /// `GStringFormatArg`, of which one field is in use at a time.
    GStringFormatArg, GStringFormatArgFields: 8 {
        i: i32 = 0,
        ui: u32 = 0,
        l: i64 = 0,
        ul: u64 = 0,
        ll: i64 = 0,
        ull: u64 = 0,
        f: f64 = 0,
        c: i8 = 0,
        s: Ptr<i8> = 0,
        gs: Ptr<GString> = 0,
    }
}

record! {
    /// `passwd`.
    Passwd, PasswdFields: 48 {
        pw_name: Ptr<i8> = 0,
        pw_passwd: Ptr<i8> = 8,
        pw_uid: u32 = 16,
        pw_gid: u32 = 20,
        pw_gecos: Ptr<i8> = 24,
        pw_dir: Ptr<i8> = 32,
        pw_shell: Ptr<i8> = 40,
    }
}

record! {
    /// `AnnotBorderStyle`.
    AnnotBorderStyle, AnnotBorderStyleFields: 72 {
        type_: u32 = 0,
        width: f64 = 8,
        dash: Ptr<f64> = 16,
        dashLength: i32 = 24,
        color: f64 = 32,
        nColorComps: i32 = 64,
    }
}

record! {
    /// `OptionalContentGroup`.
    OptionalContentGroup, OptionalContentGroupFields: 32 {
        ref_: Ref = 0,
        name: Ptr<TextString> = 8,
        viewState: u32 = 16,
        printState: u32 = 20,
        state: i32 = 24,
        inViewUsageAppDict: i32 = 28,
    }
}

record! {
    /// `OCDisplayNode`.
    OCDisplayNode, OCDisplayNodeFields: 32 {
        name: Ptr<TextString> = 0,
        ocg: Ptr<OptionalContentGroup> = 8,
        parent: Ptr<OCDisplayNode> = 16,
        children: Ptr<GList> = 24,
    }
}

record! {
    /// `Annot`.
    Annot, AnnotFields: 136 {
        doc: Ptr<PDFDoc> = 0,
        xref: Ptr<XRef> = 8,
        ref_: Ref = 16,
        type_: Ptr<GString> = 24,
        appearanceState: Ptr<GString> = 32,
        appearance: Object = 40,
        appearBuf: Ptr<GString> = 56,
        xMin: f64 = 64,
        yMin: f64 = 72,
        xMax: f64 = 80,
        yMax: f64 = 88,
        flags: u32 = 96,
        borderStyle: Ptr<AnnotBorderStyle> = 104,
        ocObj: Object = 112,
        ok: i32 = 128,
    }
}

record! {
    /// `Annots`.
    Annots, AnnotsFields: 24 {
        doc: Ptr<PDFDoc> = 0,
        annots: Ptr<Ptr<Annot>> = 8,
        nAnnots: i32 = 16,
    }
}

record! {
    /// `Lexer`.
    Lexer, LexerFields: 168 {
        streams: Ptr<Array> = 0,
        strPtr: i32 = 8,
        curStr: Object = 16,
        freeArray: i32 = 32,
        tokBuf: i8 = 36,
    }
}

record! {
    /// `ZxElement`.
    ZxElement, ZxElementFields: 72 {
        base: ZxNode = 0,
        type_: Ptr<GString> = 40,
        attrs: Ptr<GHash> = 48,
        firstAttr: Ptr<ZxAttr> = 56,
        lastAttr: Ptr<ZxAttr> = 64,
    }
}

record! {
    /// `XFAFieldLayoutInfo`.
    XFAFieldLayoutInfo, XFAFieldLayoutInfoFields: 8 {
        hAlign: u32 = 0,
        vAlign: u32 = 4,
    }
}

record! {
    /// `XFAFieldPictureInfo`.
    XFAFieldPictureInfo, XFAFieldPictureInfoFields: 16 {
        subtype: u32 = 0,
        format: Ptr<GString> = 8,
    }
}

record! {
    /// `XFAFieldBarcodeInfo`.
    XFAFieldBarcodeInfo, XFAFieldBarcodeInfoFields: 48 {
        barcodeType: Ptr<GString> = 0,
        wideNarrowRatio: f64 = 8,
        moduleWidth: f64 = 16,
        moduleHeight: f64 = 24,
        dataLength: i32 = 32,
        errorCorrectionLevel: i32 = 36,
        textLocation: Ptr<GString> = 40,
    }
}

record! {
    /// `XFAField`.
    XFAField, XFAFieldFields: 48 {
        name: Ptr<GString> = 0,
        fullName: Ptr<GString> = 8,
        value: Ptr<GString> = 16,
        layoutInfo: Ptr<XFAFieldLayoutInfo> = 24,
        pictureInfo: Ptr<XFAFieldPictureInfo> = 32,
        barcodeInfo: Ptr<XFAFieldBarcodeInfo> = 40,
    }
}

record! {
    /// `XFAScanner`.
    XFAScanner, XFAScannerFields: 16 {
        class: i32 = 0,
        fields: Ptr<GHash> = 8,
    }
}

record! {
    /// `AcroFormField`.
    AcroFormField, AcroFormFieldFields: 72 {
        acroForm: Ptr<AcroForm> = 0,
        fieldRef: Object = 8,
        fieldObj: Object = 24,
        type_: u32 = 40,
        name: Ptr<TextString> = 48,
        flags: u32 = 56,
        typeFromParent: i32 = 60,
        xfaField: Ptr<XFAField> = 64,
    }
}

record! {
    /// `AcroFormAnnotPage`.
    AcroFormAnnotPage, AcroFormAnnotPageFields: 12 {
        annotNum: i32 = 0,
        annotGen: i32 = 4,
        pageNum: i32 = 8,
    }
}

record! {
    /// `BuiltinFont`.
    BuiltinFont, BuiltinFontFields: 40 {
        name: Ptr<i8> = 0,
        defaultBaseEnc: Ptr<Ptr<i8>> = 8,
        missingWidth: i16 = 16,
        ascent: i16 = 18,
        descent: i16 = 20,
        bbox: i16 = 22,
        widths: Ptr<BuiltinFontWidths> = 32,
    }
}

record! {
    /// `BuiltinFontWidths`.
    BuiltinFontWidths, BuiltinFontWidthsFields: 16 {
        tab: Ptr<Ptr<BuiltinFontWidth>> = 0,
        size: i32 = 8,
    }
}

record! {
    /// `BuiltinFontWidth`.
    BuiltinFontWidth, BuiltinFontWidthFields: 24 {
        name: Ptr<i8> = 0,
        width: u16 = 8,
        next: Ptr<BuiltinFontWidth> = 16,
    }
}

record! {
    /// `PSTokenizer`.
    PSTokenizer, PSTokenizerFields: 24 {
        getCharFunc: Function = 0,
        data: Ptr<Void> = 8,
        charBuf: i32 = 16,
    }
}

record! {
    /// `CMapVectorEntry`.
    CMapVectorEntry, CMapVectorEntryFields: 16 {
        isVector: i32 = 0,
        either: CMapVectorEntryEither = 8,
    }
}

record! {
    /// `CMapVectorEntry_either`, of which one field is in use at a time.
    CMapVectorEntryEither, CMapVectorEntryEitherFields: 8 {
        vector: Ptr<CMapVectorEntry> = 0,
        cid: u32 = 0,
    }
}

record! {
    /// `EmbeddedFile`.
    EmbeddedFile, EmbeddedFileFields: 24 {
        name: Ptr<TextString> = 0,
        streamRef: Object = 8,
    }
}

record! {
    /// `CharCodeToUnicodeString`.
    CharCodeToUnicodeString, CharCodeToUnicodeStringFields: 40 {
        c: u32 = 0,
        u: u32 = 4,
        len: i32 = 36,
    }
}

record! {
    /// `GStringIndex`.
    GStringIndex, GStringIndexFields: 16 {
        s: Ptr<GString> = 0,
        i: i32 = 8,
    }
}

record! {
    /// `DecryptRC4State`.
    DecryptRC4State, DecryptRC4StateFields: 264 {
        state: u8 = 0,
        x: u8 = 256,
        y: u8 = 257,
        buf: i32 = 260,
    }
}

record! {
    /// `DecryptAESState`.
    DecryptAESState, DecryptAESStateFields: 228 {
        w: u32 = 0,
        state: u8 = 176,
        cbc: u8 = 192,
        buf: u8 = 208,
        bufIdx: i32 = 224,
    }
}

record! {
    /// `DecryptAES256State`.
    DecryptAES256State, DecryptAES256StateFields: 292 {
        w: u32 = 0,
        state: u8 = 240,
        cbc: u8 = 256,
        buf: u8 = 272,
        bufIdx: i32 = 288,
    }
}

record! {
    /// `DecryptStream`.
    DecryptStream, DecryptStreamFields: 392 {
        base: FilterStream = 0,
        fileKey: u8 = 16,
        algo: u32 = 48,
        keyLength: i32 = 52,
        objNum: i32 = 56,
        objGen: i32 = 60,
        objKeyLength: i32 = 64,
        objKey: u8 = 68,
        state: DecryptStreamState = 100,
    }
}

record! {
    /// `DecryptStream_state`, of which one field is in use at a time.
    DecryptStreamState, DecryptStreamStateFields: 292 {
        rc4: DecryptRC4State = 0,
        aes: DecryptAESState = 0,
        aes256: DecryptAES256State = 0,
    }
}

record! {
    /// `MD5State`.
    MD5State, MD5StateFields: 120 {
        a: u64 = 0,
        b: u64 = 8,
        c: u64 = 16,
        d: u64 = 24,
        buf: u8 = 32,
        bufLen: i32 = 96,
        msgLen: i32 = 100,
        digest: u8 = 104,
    }
}

record! {
    /// `NameToCharCodeEntry`.
    NameToCharCodeEntry, NameToCharCodeEntryFields: 16 {
        name: Ptr<i8> = 0,
        c: u32 = 8,
    }
}

record! {
    /// `UnicodeRemappingString`.
    UnicodeRemappingString, UnicodeRemappingStringFields: 40 {
        in_: u32 = 0,
        out: u32 = 4,
        len: i32 = 36,
    }
}

record! {
    /// `UnicodeMapRange`.
    UnicodeMapRange, UnicodeMapRangeFields: 16 {
        start: u32 = 0,
        end: u32 = 4,
        code: u32 = 8,
        nBytes: u32 = 12,
    }
}

record! {
    /// `UnicodeMapExt`.
    UnicodeMapExt, UnicodeMapExtFields: 24 {
        u: u32 = 0,
        code: i8 = 4,
        nBytes: u32 = 20,
    }
}

record! {
    /// `UnicodeMap_either`, of which one field is in use at a time.
    UnicodeMapEither, UnicodeMapEitherFields: 8 {
        ranges: Ptr<UnicodeMapRange> = 0,
        func: Function = 0,
    }
}

record! {
    /// `nameToUnicodeTab`.
    NameToUnicodeTab, NameToUnicodeTabFields: 16 {
        u: u32 = 0,
        name: Ptr<i8> = 8,
    }
}

record! {
    /// `Base14FontInfo`.
    Base14FontInfo, Base14FontInfoFields: 24 {
        fileName: Ptr<GString> = 0,
        fontNum: i32 = 8,
        oblique: f64 = 16,
    }
}

record! {
    /// `SysFontInfo`.
    SysFontInfo, SysFontInfoFields: 24 {
        name: Ptr<GString> = 0,
        path: Ptr<GString> = 8,
        type_: u32 = 16,
        fontNum: i32 = 20,
    }
}

record! {
    /// `JArithmeticDecoderStats`.
    JArithmeticDecoderStats, JArithmeticDecoderStatsFields: 16 {
        cxTab: Ptr<u8> = 0,
        contextSize: i32 = 8,
    }
}

record! {
    /// `JArithmeticDecoder`.
    JArithmeticDecoder, JArithmeticDecoderFields: 48 {
        buf0: u32 = 0,
        buf1: u32 = 4,
        c: u32 = 8,
        a: u32 = 12,
        ct: i32 = 16,
        prev: u32 = 20,
        str: Ptr<Stream> = 24,
        nBytesRead: u32 = 32,
        dataLen: i32 = 36,
        limitStream: i32 = 40,
        readBuf: i32 = 44,
    }
}

record! {
    /// `JBIG2Segment`.
    JBIG2Segment, JBIG2SegmentFields: 8 {
        class: i32 = 0,
        segNum: u32 = 4,
    }
}

record! {
    /// `JBIG2Bitmap`.
    JBIG2Bitmap, JBIG2BitmapFields: 32 {
        base: JBIG2Segment = 0,
        w: i32 = 8,
        h: i32 = 12,
        line: i32 = 16,
        data: Ptr<u8> = 24,
    }
}

record! {
    /// `JBIG2HuffmanDecoder`.
    JBIG2HuffmanDecoder, JBIG2HuffmanDecoderFields: 24 {
        str: Ptr<Stream> = 0,
        buf: u32 = 8,
        bufLen: u32 = 12,
        byteCounter: u32 = 16,
    }
}

record! {
    /// `JBIG2HuffmanTable`.
    JBIG2HuffmanTable, JBIG2HuffmanTableFields: 16 {
        val: i32 = 0,
        prefixLen: u32 = 4,
        rangeLen: u32 = 8,
        prefix: u32 = 12,
    }
}

record! {
    /// `JBIG2MMRDecoder`.
    JBIG2MMRDecoder, JBIG2MMRDecoderFields: 24 {
        str: Ptr<Stream> = 0,
        buf: u32 = 8,
        bufLen: u32 = 12,
        nBytesRead: u32 = 16,
        byteCounter: u32 = 20,
    }
}

record! {
    /// `JBIG2Stream`.
    JBIG2Stream, JBIG2StreamFields: 272 {
        base: FilterStream = 0,
        decoded: i32 = 16,
        globalsStream: Object = 24,
        pageW: u32 = 40,
        pageH: u32 = 44,
        curPageH: u32 = 48,
        pageDefPixel: u32 = 52,
        pageBitmap: Ptr<JBIG2Bitmap> = 56,
        defCombOp: u32 = 64,
        segments: Ptr<GList> = 72,
        globalSegments: Ptr<GList> = 80,
        curStr: Ptr<Stream> = 88,
        dataPtr: Ptr<u8> = 96,
        dataEnd: Ptr<u8> = 104,
        byteCounter: u32 = 112,
        done: i32 = 116,
        arithDecoder: Ptr<JArithmeticDecoder> = 120,
        genericRegionStats: Ptr<JArithmeticDecoderStats> = 128,
        refinementRegionStats: Ptr<JArithmeticDecoderStats> = 136,
        iadhStats: Ptr<JArithmeticDecoderStats> = 144,
        iadwStats: Ptr<JArithmeticDecoderStats> = 152,
        iaexStats: Ptr<JArithmeticDecoderStats> = 160,
        iaaiStats: Ptr<JArithmeticDecoderStats> = 168,
        iadtStats: Ptr<JArithmeticDecoderStats> = 176,
        iaitStats: Ptr<JArithmeticDecoderStats> = 184,
        iafsStats: Ptr<JArithmeticDecoderStats> = 192,
        iadsStats: Ptr<JArithmeticDecoderStats> = 200,
        iardxStats: Ptr<JArithmeticDecoderStats> = 208,
        iardyStats: Ptr<JArithmeticDecoderStats> = 216,
        iardwStats: Ptr<JArithmeticDecoderStats> = 224,
        iardhStats: Ptr<JArithmeticDecoderStats> = 232,
        iariStats: Ptr<JArithmeticDecoderStats> = 240,
        iaidStats: Ptr<JArithmeticDecoderStats> = 248,
        huffDecoder: Ptr<JBIG2HuffmanDecoder> = 256,
        mmrDecoder: Ptr<JBIG2MMRDecoder> = 264,
    }
}

record! {
    /// `CCITTCode`.
    CCITTCode, CCITTCodeFields: 4 {
        bits: i16 = 0,
        n: i16 = 2,
    }
}

record! {
    /// `JBIG2BitmapPtr`.
    JBIG2BitmapPtr, JBIG2BitmapPtrFields: 16 {
        p: Ptr<u8> = 0,
        shift: i32 = 8,
        x: i32 = 12,
    }
}

record! {
    /// `JBIG2SymbolDict`.
    JBIG2SymbolDict, JBIG2SymbolDictFields: 40 {
        base: JBIG2Segment = 0,
        size: u32 = 8,
        bitmaps: Ptr<Ptr<JBIG2Bitmap>> = 16,
        genericRegionStats: Ptr<JArithmeticDecoderStats> = 24,
        refinementRegionStats: Ptr<JArithmeticDecoderStats> = 32,
    }
}

record! {
    /// `JBIG2PatternDict`.
    JBIG2PatternDict, JBIG2PatternDictFields: 24 {
        base: JBIG2Segment = 0,
        size: u32 = 8,
        bitmaps: Ptr<Ptr<JBIG2Bitmap>> = 16,
    }
}

record! {
    /// `JBIG2CodeTable`.
    JBIG2CodeTable, JBIG2CodeTableFields: 16 {
        base: JBIG2Segment = 0,
        table: Ptr<JBIG2HuffmanTable> = 8,
    }
}

record! {
    /// `JPXColorSpecCIELab`.
    JPXColorSpecCIELab, JPXColorSpecCIELabFields: 28 {
        rl: u32 = 0,
        ol: u32 = 4,
        ra: u32 = 8,
        oa: u32 = 12,
        rb: u32 = 16,
        ob: u32 = 20,
        il: u32 = 24,
    }
}

record! {
    /// `JPXColorSpecEnumerated`.
    JPXColorSpecEnumerated, JPXColorSpecEnumeratedFields: 32 {
        type_: u32 = 0,
        either: JPXColorSpecEnumeratedEither = 4,
    }
}

record! {
    /// `JPXColorSpecEnumerated_either`, of which one field is in use at a time.
    JPXColorSpecEnumeratedEither, JPXColorSpecEnumeratedEitherFields: 28 {
        cieLab: JPXColorSpecCIELab = 0,
    }
}

record! {
    /// `JPXColorSpec`.
    JPXColorSpec, JPXColorSpecFields: 40 {
        meth: u32 = 0,
        prec: i32 = 4,
        either: JPXColorSpecEither = 8,
    }
}

record! {
    /// `JPXColorSpec_either`, of which one field is in use at a time.
    JPXColorSpecEither, JPXColorSpecEitherFields: 32 {
        enumerated: JPXColorSpecEnumerated = 0,
    }
}

record! {
    /// `JPXPalette`.
    JPXPalette, JPXPaletteFields: 24 {
        nEntries: u32 = 0,
        nComps: u32 = 4,
        bpc: Ptr<u32> = 8,
        c: Ptr<i32> = 16,
    }
}

record! {
    /// `JPXCompMap`.
    JPXCompMap, JPXCompMapFields: 32 {
        nChannels: u32 = 0,
        comp: Ptr<u32> = 8,
        type_: Ptr<u32> = 16,
        pComp: Ptr<u32> = 24,
    }
}

record! {
    /// `JPXChannelDefn`.
    JPXChannelDefn, JPXChannelDefnFields: 32 {
        nChannels: u32 = 0,
        idx: Ptr<u32> = 8,
        type_: Ptr<u32> = 16,
        assoc: Ptr<u32> = 24,
    }
}

record! {
    /// `JPXTagTreeNode`.
    JPXTagTreeNode, JPXTagTreeNodeFields: 8 {
        finished: i32 = 0,
        val: u32 = 4,
    }
}

record! {
    /// `JPXCodeBlock`.
    JPXCodeBlock, JPXCodeBlockFields: 96 {
        x0: u32 = 0,
        y0: u32 = 4,
        x1: u32 = 8,
        y1: u32 = 12,
        seen: i32 = 16,
        lBlock: u32 = 20,
        nextPass: u32 = 24,
        nZeroBitPlanes: u32 = 28,
        included: u32 = 32,
        nCodingPasses: u32 = 36,
        dataLen: Ptr<u32> = 40,
        dataLenSize: u32 = 48,
        coeffs: Ptr<i32> = 56,
        touched: Ptr<i8> = 64,
        len: u16 = 72,
        arithDecoder: Ptr<JArithmeticDecoder> = 80,
        stats: Ptr<JArithmeticDecoderStats> = 88,
    }
}

record! {
    /// `JPXSubband`.
    JPXSubband, JPXSubbandFields: 40 {
        nXCBs: u32 = 0,
        nYCBs: u32 = 4,
        maxTTLevel: u32 = 8,
        inclusion: Ptr<JPXTagTreeNode> = 16,
        zeroBitPlane: Ptr<JPXTagTreeNode> = 24,
        cbs: Ptr<JPXCodeBlock> = 32,
    }
}

record! {
    /// `JPXPrecinct`.
    JPXPrecinct, JPXPrecinctFields: 8 {
        subbands: Ptr<JPXSubband> = 0,
    }
}

record! {
    /// `JPXResLevel`.
    JPXResLevel, JPXResLevelFields: 104 {
        precinctWidth: u32 = 0,
        precinctHeight: u32 = 4,
        nPrecincts: u32 = 8,
        x0: u32 = 12,
        y0: u32 = 16,
        x1: u32 = 20,
        y1: u32 = 24,
        bx0: u32 = 28,
        by0: u32 = 40,
        bx1: u32 = 52,
        by1: u32 = 64,
        codeBlockW: u32 = 76,
        codeBlockH: u32 = 80,
        cbW: u32 = 84,
        cbH: u32 = 88,
        empty: i32 = 92,
        precincts: Ptr<JPXPrecinct> = 96,
    }
}

record! {
    /// `JPXTileComp`.
    JPXTileComp, JPXTileCompFields: 120 {
        sgned: i32 = 0,
        prec: u32 = 4,
        hSep: u32 = 8,
        vSep: u32 = 12,
        style: u32 = 16,
        nDecompLevels: u32 = 20,
        codeBlockW: u32 = 24,
        codeBlockH: u32 = 28,
        codeBlockStyle: u32 = 32,
        transform: u32 = 36,
        quantStyle: u32 = 40,
        quantSteps: Ptr<u32> = 48,
        nQuantSteps: u32 = 56,
        x0: u32 = 60,
        y0: u32 = 64,
        x1: u32 = 68,
        y1: u32 = 72,
        x0r: u32 = 76,
        y0r: u32 = 80,
        w: u32 = 84,
        h: u32 = 88,
        data: Ptr<i32> = 96,
        buf: Ptr<i32> = 104,
        resLevels: Ptr<JPXResLevel> = 112,
    }
}

record! {
    /// `JPXTile`.
    JPXTile, JPXTileFields: 72 {
        init: i32 = 0,
        progOrder: u32 = 4,
        nLayers: u32 = 8,
        multiComp: u32 = 12,
        x0: u32 = 16,
        y0: u32 = 20,
        x1: u32 = 24,
        y1: u32 = 28,
        maxNDecompLevels: u32 = 32,
        maxNPrecincts: u32 = 36,
        comp: u32 = 40,
        res: u32 = 44,
        precinct: u32 = 48,
        layer: u32 = 52,
        done: i32 = 56,
        nextTilePart: u32 = 60,
        tileComps: Ptr<JPXTileComp> = 64,
    }
}

record! {
    /// `JPXImage`.
    JPXImage, JPXImageFields: 72 {
        xSize: u32 = 0,
        ySize: u32 = 4,
        xOffset: u32 = 8,
        yOffset: u32 = 12,
        xTileSize: u32 = 16,
        yTileSize: u32 = 20,
        xTileOffset: u32 = 24,
        yTileOffset: u32 = 28,
        xSizeR: u32 = 32,
        ySizeR: u32 = 36,
        xOffsetR: u32 = 40,
        yOffsetR: u32 = 44,
        nComps: u32 = 48,
        nXTiles: u32 = 52,
        nYTiles: u32 = 56,
        tiles: Ptr<JPXTile> = 64,
    }
}

record! {
    /// `JPXStream`.
    JPXStream, JPXStreamFields: 328 {
        base: FilterStream = 0,
        bufStr: Ptr<BufStream> = 16,
        decoded: i32 = 24,
        nComps: u32 = 28,
        bpc: Ptr<u32> = 32,
        width: u32 = 40,
        height: u32 = 44,
        reduction: i32 = 48,
        haveImgHdr: i32 = 52,
        cs: JPXColorSpec = 56,
        haveCS: i32 = 96,
        palette: JPXPalette = 104,
        havePalette: i32 = 128,
        compMap: JPXCompMap = 136,
        haveCompMap: i32 = 168,
        channelDefn: JPXChannelDefn = 176,
        haveChannelDefn: i32 = 208,
        img: JPXImage = 216,
        bitBuf: u32 = 288,
        bitBufLen: i32 = 292,
        bitBufSkip: i32 = 296,
        byteCount: u32 = 300,
        curX: u32 = 304,
        curY: u32 = 308,
        curComp: u32 = 312,
        readBuf: u32 = 316,
        readBufLen: u32 = 320,
    }
}

record! {
    /// `SecurityHandler`.
    SecurityHandler, SecurityHandlerFields: 16 {
        class: i32 = 0,
        doc: Ptr<PDFDoc> = 8,
    }
}

record! {
    /// `StandardSecurityHandler`.
    StandardSecurityHandler, StandardSecurityHandlerFields: 128 {
        base: SecurityHandler = 0,
        permFlags: i32 = 16,
        ownerPasswordOk: i32 = 20,
        fileKey: u8 = 24,
        fileKeyLength: i32 = 56,
        encVersion: i32 = 60,
        encRevision: i32 = 64,
        encAlgorithm: u32 = 68,
        encryptMetadata: i32 = 72,
        ownerKey: Ptr<GString> = 80,
        userKey: Ptr<GString> = 88,
        ownerEnc: Ptr<GString> = 96,
        userEnc: Ptr<GString> = 104,
        fileID: Ptr<GString> = 112,
        ok: i32 = 120,
    }
}

record! {
    /// `DisplayState`.
    DisplayState, DisplayStateFields: 120 {
        maxTileWidth: i32 = 0,
        maxTileHeight: i32 = 4,
        tileCacheSize: i32 = 8,
        nWorkerThreads: i32 = 12,
        colorMode: u32 = 16,
        bitmapRowPad: i32 = 20,
        tileMap: Ptr<TileMap> = 24,
        tileCache: Ptr<TileCache> = 32,
        tileCompositor: Ptr<TileCompositor> = 40,
        paperColor: u8 = 48,
        matteColor: u8 = 51,
        selectColor: u8 = 54,
        reverseVideo: i32 = 60,
        doc: Ptr<PDFDoc> = 64,
        winW: i32 = 72,
        winH: i32 = 76,
        displayMode: u32 = 80,
        zoom: f64 = 88,
        rotate: i32 = 96,
        scrollPage: i32 = 100,
        scrollX: i32 = 104,
        scrollY: i32 = 108,
        selectRects: Ptr<GList> = 112,
    }
}

record! {
    /// `TextPage`.
    TextPage, TextPageFields: 296 {
        control: TextOutputControl = 0,
        remapping: Ptr<UnicodeRemapping> = 96,
        uBuf: Ptr<u32> = 104,
        uBufSize: i32 = 112,
        pageWidth: f64 = 120,
        pageHeight: f64 = 128,
        charPos: i32 = 136,
        curFont: Ptr<TextFontInfo> = 144,
        curFontSize: f64 = 152,
        curRot: i32 = 160,
        diagonal: i32 = 164,
        rotated: i32 = 168,
        nTinyChars: i32 = 172,
        actualText: Ptr<u32> = 176,
        actualTextLen: i32 = 184,
        actualTextX0: f64 = 192,
        actualTextY0: f64 = 200,
        actualTextX1: f64 = 208,
        actualTextY1: f64 = 216,
        actualTextNBytes: i32 = 224,
        chars: Ptr<GList> = 232,
        fonts: Ptr<GList> = 240,
        underlines: Ptr<GList> = 248,
        links: Ptr<GList> = 256,
        findCols: Ptr<GList> = 264,
        lastFindXMin: f64 = 272,
        lastFindYMin: f64 = 280,
        haveLastFind: i32 = 288,
        problematic: i32 = 292,
    }
}

record! {
    /// `TextOutputControl`.
    TextOutputControl, TextOutputControlFields: 96 {
        mode: u32 = 0,
        fixedPitch: f64 = 8,
        fixedLineSpacing: f64 = 16,
        html: i32 = 24,
        clipText: i32 = 28,
        discardDiagonalText: i32 = 32,
        discardRotatedText: i32 = 36,
        discardInvisibleText: i32 = 40,
        discardClippedText: i32 = 44,
        splitRotatedWords: i32 = 48,
        overlapHandling: u32 = 52,
        separateLargeChars: i32 = 56,
        insertBOM: i32 = 60,
        marginLeft: f64 = 64,
        marginRight: f64 = 72,
        marginTop: f64 = 80,
        marginBottom: f64 = 88,
    }
}

record! {
    /// `TextFontInfo`.
    TextFontInfo, TextFontInfoFields: 48 {
        fontID: Ref = 0,
        fontName: Ptr<GString> = 8,
        flags: i32 = 16,
        mWidth: f64 = 24,
        ascent: f64 = 32,
        descent: f64 = 40,
    }
}

record! {
    /// `TextPosition`.
    TextPosition, TextPositionFields: 16 {
        colIdx: i32 = 0,
        parIdx: i32 = 4,
        lineIdx: i32 = 8,
        charIdx: i32 = 12,
    }
}

record! {
    /// `PDFHistory`.
    PDFHistory, PDFHistoryFields: 16 {
        fileName: Ptr<GString> = 0,
        page: i32 = 8,
    }
}

record! {
    /// `StandardAuthData`.
    StandardAuthData, StandardAuthDataFields: 16 {
        ownerPassword: Ptr<GString> = 0,
        userPassword: Ptr<GString> = 8,
    }
}

record! {
    /// `ZxAttr`.
    ZxAttr, ZxAttrFields: 32 {
        name: Ptr<GString> = 0,
        value: Ptr<GString> = 8,
        parent: Ptr<ZxElement> = 16,
        next: Ptr<ZxAttr> = 24,
    }
}

record! {
    /// `ZxDocTypeDecl`.
    ZxDocTypeDecl, ZxDocTypeDeclFields: 48 {
        base: ZxNode = 0,
        name: Ptr<GString> = 40,
    }
}

record! {
    /// `ZxXMLDecl`.
    ZxXMLDecl, ZxXMLDeclFields: 64 {
        base: ZxNode = 0,
        version: Ptr<GString> = 40,
        encoding: Ptr<GString> = 48,
        standalone: u8 = 56,
    }
}

record! {
    /// `ZxNode`.
    ZxNode, ZxNodeFields: 40 {
        class: i32 = 0,
        next: Ptr<ZxNode> = 8,
        parent: Ptr<ZxNode> = 16,
        firstChild: Ptr<ZxNode> = 24,
        lastChild: Ptr<ZxNode> = 32,
    }
}

record! {
    /// `ZxDoc`.
    ZxDoc, ZxDocFields: 80 {
        base: ZxNode = 0,
        xmlDecl: Ptr<ZxXMLDecl> = 40,
        docTypeDecl: Ptr<ZxDocTypeDecl> = 48,
        root: Ptr<ZxElement> = 56,
        parsePtr: Ptr<i8> = 64,
        parseEnd: Ptr<i8> = 72,
    }
}

record! {
    /// `ZxComment`.
    ZxComment, ZxCommentFields: 48 {
        base: ZxNode = 0,
        text: Ptr<GString> = 40,
    }
}

record! {
    /// `ZxPI`.
    ZxPI, ZxPIFields: 56 {
        base: ZxNode = 0,
        target: Ptr<GString> = 40,
        text: Ptr<GString> = 48,
    }
}

record! {
    /// `ZxCharData`.
    ZxCharData, ZxCharDataFields: 56 {
        base: ZxNode = 0,
        data: Ptr<GString> = 40,
        parsed: u8 = 48,
    }
}

record! {
    /// `libavl_allocator`.
    LibavlAllocator, LibavlAllocatorFields: 16 {
        libavl_malloc: Function = 0,
        libavl_free: Function = 8,
    }
}

record! {
    /// `avl_table`.
    AvlTable, AvlTableFields: 48 {
        avl_root: Ptr<AvlNode> = 0,
        avl_compare: Function = 8,
        avl_param: Ptr<Void> = 16,
        avl_alloc: Ptr<LibavlAllocator> = 24,
        avl_count: u64 = 32,
        avl_generation: u64 = 40,
    }
}

record! {
    /// `avl_node`.
    AvlNode, AvlNodeFields: 32 {
        avl_link: Ptr<AvlNode> = 0,
        avl_data: Ptr<Void> = 16,
        avl_balance: i8 = 24,
    }
}

record! {
    /// `avl_traverser`.
    AvlTraverser, AvlTraverserFields: 288 {
        avl_table: Ptr<AvlTable> = 0,
        avl_node: Ptr<AvlNode> = 8,
        avl_stack: Ptr<AvlNode> = 16,
        avl_height: u64 = 272,
        avl_generation: u64 = 280,
    }
}

record! {
    /// `z_stream_s`.
    ZStreamS, ZStreamSFields: 112 {
        next_in: Ptr<u8> = 0,
        avail_in: u32 = 8,
        total_in: u64 = 16,
        next_out: Ptr<u8> = 24,
        avail_out: u32 = 32,
        total_out: u64 = 40,
        msg: Ptr<i8> = 48,
        state: Ptr<InternalState> = 56,
        zalloc: Function = 64,
        zfree: Function = 72,
        opaque: Ptr<Void> = 80,
        data_type: i32 = 88,
        adler: u64 = 96,
        reserved: u64 = 104,
    }
}

record! {
    /// `gz_header_s`.
    GzHeaderS, GzHeaderSFields: 80 {
        text: i32 = 0,
        time: u64 = 8,
        xflags: i32 = 16,
        os: i32 = 20,
        extra: Ptr<u8> = 24,
        extra_len: u32 = 32,
        extra_max: u32 = 36,
        name: Ptr<u8> = 40,
        name_max: u32 = 48,
        comment: Ptr<u8> = 56,
        comm_max: u32 = 64,
        hcrc: i32 = 68,
        done: i32 = 72,
    }
}

/// `gzFile_s`, whose insides nothing here looks at.
pub struct GzFileS;

impl Stored for GzFileS {
    const SIZE: usize = 1;
}

record! {
    /// `key_entry`.
    KeyEntry, KeyEntryFields: 24 {
        pdfname: Ptr<i8> = 0,
        t1name: Ptr<i8> = 8,
        value: f32 = 16,
        valid: i32 = 20,
    }
}

record! {
    /// `_subfont_entry`.
    SubfontEntry, SubfontEntryFields: 2064 {
        infix: Ptr<i8> = 0,
        charcodes: i64 = 8,
        next: Ptr<SubfontEntry> = 2056,
    }
}

record! {
    /// `sfd_entry`.
    SfdEntry, SfdEntryFields: 16 {
        name: Ptr<i8> = 0,
        subfont: Ptr<SubfontEntry> = 8,
    }
}

record! {
    /// `fe_entry`.
    FeEntry, FeEntryFields: 32 {
        fe_objnum: i32 = 0,
        name: Ptr<i8> = 8,
        glyph_names: Ptr<Ptr<i8>> = 16,
        tx_tree: Ptr<AvlTable> = 24,
    }
}

record! {
    /// `glyph_unicode_entry`.
    GlyphUnicodeEntry, GlyphUnicodeEntryFields: 24 {
        name: Ptr<i8> = 0,
        code: i32 = 8,
        unicode_seq: Ptr<i8> = 16,
    }
}

record! {
    /// `fm_entry`.
    FmEntry, FmEntryFields: 80 {
        tfm_name: Ptr<i8> = 0,
        sfd_name: Ptr<i8> = 8,
        ps_name: Ptr<i8> = 16,
        fd_flags: i32 = 24,
        slant: i32 = 28,
        extend: i32 = 32,
        encname: Ptr<i8> = 40,
        ff_name: Ptr<i8> = 48,
        type_: u16 = 56,
        pid: i16 = 58,
        eid: i16 = 60,
        subfont: Ptr<SubfontEntry> = 64,
        links: u16 = 72,
        in_use: i32 = 76,
    }
}

record! {
    /// `intparm`.
    Intparm, IntparmFields: 8 {
        val: i32 = 0,
        set: i32 = 4,
    }
}

record! {
    /// `fd_entry_`.
    FdEntry, FdEntryFields: 176 {
        fd_objnum: i32 = 0,
        fontname: Ptr<i8> = 8,
        subset_tag: Ptr<i8> = 16,
        ff_found: i32 = 24,
        ff_objnum: i32 = 28,
        fn_objnum: i32 = 32,
        all_glyphs: i32 = 36,
        write_ttf_glyph_names: i32 = 40,
        font_dim: Intparm = 44,
        fe: Ptr<FeEntry> = 136,
        builtin_glyph_names: Ptr<Ptr<i8>> = 144,
        fm: Ptr<FmEntry> = 152,
        tx_tree: Ptr<AvlTable> = 160,
        gl_tree: Ptr<AvlTable> = 168,
    }
}

record! {
    /// `cw_entry_`.
    CwEntry, CwEntryFields: 16 {
        cw_objnum: i32 = 0,
        width: Ptr<i32> = 8,
    }
}

record! {
    /// `fo_entry_`.
    FoEntry, FoEntryFields: 56 {
        fo_objnum: i32 = 0,
        tex_font: i32 = 4,
        fm: Ptr<FmEntry> = 8,
        fd: Ptr<FdEntry> = 16,
        fe: Ptr<FeEntry> = 24,
        cw: Ptr<CwEntry> = 32,
        first_char: i32 = 40,
        last_char: i32 = 44,
        tounicode_objnum: i32 = 48,
    }
}

record! {
    /// `ff_entry`.
    FfEntry, FfEntryFields: 16 {
        ff_name: Ptr<i8> = 0,
        ff_path: Ptr<i8> = 8,
    }
}

record! {
    /// `chardesc`.
    Chardesc, ChardescFields: 40 {
        charcode: i32 = 0,
        cwidth: i32 = 4,
        cheight: i32 = 8,
        xoff: i32 = 12,
        yoff: i32 = 16,
        xescape: i32 = 20,
        rastersize: i32 = 24,
        raster: Ptr<i32> = 32,
    }
}

record! {
    /// `oentry_`.
    Oentry, OentryFields: 8 {
        int0: i32 = 0,
        objptr: i32 = 4,
    }
}

record! {
    /// `mitem`.
    Mitem, MitemFields: 24 {
        mode: u32 = 0,
        type_: u32 = 4,
        line: Ptr<i8> = 8,
        lineno: i32 = 16,
    }
}

record! {
    /// `regex_t`.
    RegexT, RegexTFields: 16 {
        re_nsub: u64 = 0,
        pattern: Ptr<Void> = 8,
    }
}

record! {
    /// `regmatch_t`.
    RegmatchT, RegmatchTFields: 8 {
        rm_so: i32 = 0,
        rm_eo: i32 = 4,
    }
}

record! {
    /// `md5_state_s`.
    Md5StateS, Md5StateSFields: 88 {
        count: u32 = 0,
        abcd: u32 = 8,
        buf: u8 = 24,
    }
}

record! {
    /// `__jmp_buf_tag`.
    JmpBufTag, JmpBufTagFields: 200 {
        state: i64 = 0,
    }
}

record! {
    /// `png_color_struct`.
    PngColorStruct, PngColorStructFields: 3 {
        red: u8 = 0,
        green: u8 = 1,
        blue: u8 = 2,
    }
}

record! {
    /// `png_color_16_struct`.
    PngColor16Struct, PngColor16StructFields: 10 {
        index: u8 = 0,
        red: u16 = 2,
        green: u16 = 4,
        blue: u16 = 6,
        gray: u16 = 8,
    }
}

record! {
    /// `png_color_8_struct`.
    PngColor8Struct, PngColor8StructFields: 5 {
        red: u8 = 0,
        green: u8 = 1,
        blue: u8 = 2,
        gray: u8 = 3,
        alpha: u8 = 4,
    }
}

record! {
    /// `png_sPLT_entry_struct`.
    PngSPLTEntryStruct, PngSPLTEntryStructFields: 10 {
        red: u16 = 0,
        green: u16 = 2,
        blue: u16 = 4,
        alpha: u16 = 6,
        frequency: u16 = 8,
    }
}

record! {
    /// `png_sPLT_struct`.
    PngSPLTStruct, PngSPLTStructFields: 32 {
        name: Ptr<i8> = 0,
        depth: u8 = 8,
        entries: Ptr<PngSPLTEntryStruct> = 16,
        nentries: i32 = 24,
    }
}

record! {
    /// `png_text_struct`.
    PngTextStruct, PngTextStructFields: 56 {
        compression: i32 = 0,
        key: Ptr<i8> = 8,
        text: Ptr<i8> = 16,
        text_length: u64 = 24,
        itxt_length: u64 = 32,
        lang: Ptr<i8> = 40,
        lang_key: Ptr<i8> = 48,
    }
}

record! {
    /// `png_time_struct`.
    PngTimeStruct, PngTimeStructFields: 8 {
        year: u16 = 0,
        month: u8 = 2,
        day: u8 = 3,
        hour: u8 = 4,
        minute: u8 = 5,
        second: u8 = 6,
    }
}

record! {
    /// `png_unknown_chunk_t`.
    PngUnknownChunkT, PngUnknownChunkTFields: 32 {
        name: u8 = 0,
        data: Ptr<u8> = 8,
        size: u64 = 16,
        location: u8 = 24,
    }
}

record! {
    /// `png_row_info_struct`.
    PngRowInfoStruct, PngRowInfoStructFields: 24 {
        width: u32 = 0,
        rowbytes: u64 = 8,
        color_type: u8 = 16,
        bit_depth: u8 = 17,
        channels: u8 = 18,
        pixel_depth: u8 = 19,
    }
}

record! {
    /// `colstack_type`.
    ColstackType, ColstackTypeFields: 64 {
        page_stack: Ptr<Ptr<i8>> = 0,
        form_stack: Ptr<Ptr<i8>> = 8,
        page_current: Ptr<i8> = 16,
        form_current: Ptr<i8> = 24,
        form_init: Ptr<i8> = 32,
        page_size: i32 = 40,
        form_size: i32 = 44,
        page_used: i32 = 48,
        form_used: i32 = 52,
        literal_mode: i32 = 56,
        page_start: i32 = 60,
    }
}

record! {
    /// `matrix_entry`.
    MatrixEntry, MatrixEntryFields: 48 {
        a: f64 = 0,
        b: f64 = 8,
        c: f64 = 16,
        d: f64 = 24,
        e: f64 = 32,
        f: f64 = 40,
    }
}

record! {
    /// `pos_entry`.
    PosEntry, PosEntryFields: 12 {
        pos_h: i32 = 0,
        pos_v: i32 = 4,
        matrix_stack: i32 = 8,
    }
}

record! {
    /// `packet_entry`.
    PacketEntry, PacketEntryFields: 16 {
        dataptr: Ptr<i8> = 0,
        len: i32 = 8,
    }
}

record! {
    /// `vf_entry`.
    VfEntry, VfEntryFields: 24 {
        data: Ptr<Ptr<i8>> = 0,
        len: Ptr<i32> = 8,
        char_count: i32 = 16,
    }
}

record! {
    /// `JPG_IMAGE_INFO`.
    JpgImageInfo, JpgImageInfoFields: 24 {
        color_space: i32 = 0,
        bits_per_component: u8 = 4,
        length: u64 = 8,
        file: Ptr<IoFile> = 16,
    }
}

record! {
    /// `png_image_struct`.
    PngImageStruct, PngImageStructFields: 16 {
        png_ptr: Ptr<PngStructDef> = 0,
        info_ptr: Ptr<PngInfoDef> = 8,
    }
}

record! {
    /// `pdf_image_struct`.
    PdfImageStruct, PdfImageStructFields: 24 {
        orig_x: i32 = 0,
        orig_y: i32 = 4,
        selected_page: i32 = 8,
        page_box: i32 = 12,
        doc: Ptr<Void> = 16,
    }
}

record! {
    /// `JBIG2_IMAGE_INFO`.
    Jbig2ImageInfo, Jbig2ImageInfoFields: 16 {
        selected_page: i32 = 0,
        file: Ptr<IoFile> = 8,
    }
}

record! {
    /// `_image_struct`, of which one field is in use at a time.
    ImageStruct, ImageStructFields: 16 {
        pdf: Ptr<PdfImageStruct> = 0,
        png: PngImageStruct = 0,
        jpg: Ptr<JpgImageInfo> = 0,
        jbig2: Ptr<Jbig2ImageInfo> = 0,
    }
}

record! {
    /// `image_entry`.
    ImageEntry, ImageEntryFields: 64 {
        image_name: Ptr<i8> = 0,
        image_type: i32 = 8,
        color_type: i32 = 12,
        width: i32 = 16,
        height: i32 = 20,
        rotate: i32 = 24,
        x_res: i32 = 28,
        y_res: i32 = 32,
        num_pages: i32 = 36,
        colorspace_ref: i32 = 40,
        group_ref: i32 = 44,
        image_struct: ImageStruct = 48,
    }
}

record! {
    /// `_LITEM`.
    Litem, LitemFields: 24 {
        prev: Ptr<Litem> = 0,
        next: Ptr<Litem> = 8,
        d: Ptr<Void> = 16,
    }
}

record! {
    /// `_LIST`.
    List, ListFields: 24 {
        first: Ptr<Litem> = 0,
        last: Ptr<Litem> = 8,
        tree: Ptr<AvlTable> = 16,
    }
}

record! {
    /// `_SEGINFO`.
    Seginfo, SeginfoFields: 104 {
        segnum: u64 = 0,
        isrefered: i32 = 8,
        refers: i32 = 12,
        seghdrflags: u32 = 16,
        pageassocsizeflag: i32 = 20,
        reftosegcount: u32 = 24,
        countofrefered: u32 = 28,
        fieldlen: u32 = 32,
        segnumwidth: u32 = 36,
        segpage: i64 = 40,
        segdatalen: u64 = 48,
        hdrstart: i64 = 56,
        hdrend: i64 = 64,
        datastart: i64 = 72,
        dataend: i64 = 80,
        endofstripeflag: i32 = 88,
        endofpageflag: i32 = 92,
        pageinfoflag: i32 = 96,
        endoffileflag: i32 = 100,
    }
}

record! {
    /// `_PAGEINFO`.
    Pageinfo, PageinfoFields: 64 {
        segments: List = 0,
        pagenum: u64 = 24,
        width: u32 = 32,
        height: u32 = 36,
        xres: u32 = 40,
        yres: u32 = 44,
        pagesegmentflags: u32 = 48,
        stripinginfo: u32 = 52,
        stripedheight: u32 = 56,
    }
}

record! {
    /// `_FILEINFO`.
    Fileinfo, FileinfoFields: 112 {
        file: Ptr<IoFile> = 0,
        filename: Ptr<i8> = 8,
        filesize: i64 = 16,
        pages: List = 24,
        page0: List = 48,
        filehdrflags: u32 = 72,
        sequentialaccess: i32 = 76,
        numofpages: u64 = 80,
        streamstart: i64 = 88,
        pdfpage0objnum: u64 = 96,
        phase: u32 = 104,
    }
}

record! {
    /// `cc_entry`.
    CcEntry, CcEntryFields: 16 {
        nargs: u8 = 0,
        bottom: i32 = 4,
        clear: i32 = 8,
        valid: i32 = 12,
    }
}

record! {
    /// `cs_entry`.
    CsEntry, CsEntryFields: 32 {
        name: Ptr<i8> = 0,
        data: Ptr<u8> = 8,
        len: u16 = 16,
        cslen: u16 = 18,
        used: i32 = 20,
        valid: i32 = 24,
    }
}

record! {
    /// `kpse_glyph_file_type`.
    KpseGlyphFileType, KpseGlyphFileTypeFields: 24 {
        name: Ptr<i8> = 0,
        dpi: u32 = 8,
        format: u32 = 12,
        source: u32 = 16,
    }
}

record! {
    /// `dirtab_entry`.
    DirtabEntry, DirtabEntryFields: 16 {
        tag: i8 = 0,
        checksum: u32 = 4,
        offset: u32 = 8,
        length: u32 = 12,
    }
}

record! {
    /// `cmap_entry`.
    CmapEntry, CmapEntryFields: 12 {
        platform_id: u16 = 0,
        encoding_id: u16 = 2,
        offset: u32 = 4,
        format: u16 = 8,
    }
}

record! {
    /// `seg_entry`.
    SegEntry, SegEntryFields: 8 {
        endCode: u16 = 0,
        startCode: u16 = 2,
        idDelta: u16 = 4,
        idRangeOffset: u16 = 6,
    }
}

record! {
    /// `glyph_entry`.
    GlyphEntry, GlyphEntryFields: 32 {
        offset: i32 = 0,
        newoffset: i32 = 4,
        advWidth: u16 = 8,
        lsb: i16 = 10,
        name: Ptr<i8> = 16,
        newindex: i16 = 24,
        name_index: u16 = 26,
    }
}

record! {
    /// `ttfenc_entry`.
    TtfencEntry, TtfencEntryFields: 24 {
        name: Ptr<i8> = 0,
        code: i64 = 8,
        newindex: i64 = 16,
    }
}

record! {
    /// `name_record`.
    NameRecord, NameRecordFields: 16 {
        platform_id: u16 = 0,
        encoding_id: u16 = 2,
        language_id: u16 = 4,
        name_id: u16 = 6,
        length: u16 = 8,
        offset: u16 = 10,
        new_offset: u16 = 12,
        new_length: u16 = 14,
    }
}

record! {
    /// `ttf_cmap_entry`.
    TtfCmapEntry, TtfCmapEntryFields: 24 {
        ttf_name: Ptr<i8> = 0,
        pid: u16 = 8,
        eid: u16 = 10,
        table: Ptr<i64> = 16,
    }
}

record! {
    /// `png_compression_buffer`.
    PngCompressionBuffer, PngCompressionBufferFields: 16 {
        next: Ptr<PngCompressionBuffer> = 0,
        output: u8 = 8,
    }
}

record! {
    /// `png_xy`.
    PngXy, PngXyFields: 32 {
        redx: i32 = 0,
        redy: i32 = 4,
        greenx: i32 = 8,
        greeny: i32 = 12,
        bluex: i32 = 16,
        bluey: i32 = 20,
        whitex: i32 = 24,
        whitey: i32 = 28,
    }
}

record! {
    /// `png_XYZ`.
    PngXyz, PngXyzFields: 36 {
        red_X: i32 = 0,
        red_Y: i32 = 4,
        red_Z: i32 = 8,
        green_X: i32 = 12,
        green_Y: i32 = 16,
        green_Z: i32 = 20,
        blue_X: i32 = 24,
        blue_Y: i32 = 28,
        blue_Z: i32 = 32,
    }
}

record! {
    /// `png_colorspace`.
    PngColorspace, PngColorspaceFields: 76 {
        gamma: i32 = 0,
        end_points_xy: PngXy = 4,
        end_points_XYZ: PngXyz = 36,
        rendering_intent: u16 = 72,
        flags: u16 = 74,
    }
}

record! {
    /// `png_struct_def`.
    PngStructDef, PngStructDefFields: 1264 {
        jmp_buf_local: JmpBufTag = 0,
        longjmp_fn: Function = 200,
        jmp_buf_ptr: Ptr<[JmpBufTag; 1]> = 208,
        jmp_buf_size: u64 = 216,
        error_fn: Function = 224,
        warning_fn: Function = 232,
        error_ptr: Ptr<Void> = 240,
        write_data_fn: Function = 248,
        read_data_fn: Function = 256,
        io_ptr: Ptr<Void> = 264,
        read_user_transform_fn: Function = 272,
        write_user_transform_fn: Function = 280,
        user_transform_ptr: Ptr<Void> = 288,
        user_transform_depth: u8 = 296,
        user_transform_channels: u8 = 297,
        mode: u32 = 300,
        flags: u32 = 304,
        transformations: u32 = 308,
        zowner: u32 = 312,
        zstream: ZStreamS = 320,
        zbuffer_list: Ptr<PngCompressionBuffer> = 432,
        zbuffer_size: u32 = 440,
        zlib_level: i32 = 444,
        zlib_method: i32 = 448,
        zlib_window_bits: i32 = 452,
        zlib_mem_level: i32 = 456,
        zlib_strategy: i32 = 460,
        zlib_text_level: i32 = 464,
        zlib_text_method: i32 = 468,
        zlib_text_window_bits: i32 = 472,
        zlib_text_mem_level: i32 = 476,
        zlib_text_strategy: i32 = 480,
        zlib_set_level: i32 = 484,
        zlib_set_method: i32 = 488,
        zlib_set_window_bits: i32 = 492,
        zlib_set_mem_level: i32 = 496,
        zlib_set_strategy: i32 = 500,
        width: u32 = 504,
        height: u32 = 508,
        num_rows: u32 = 512,
        usr_width: u32 = 516,
        rowbytes: u64 = 520,
        iwidth: u32 = 528,
        row_number: u32 = 532,
        chunk_name: u32 = 536,
        prev_row: Ptr<u8> = 544,
        row_buf: Ptr<u8> = 552,
        try_row: Ptr<u8> = 560,
        tst_row: Ptr<u8> = 568,
        info_rowbytes: u64 = 576,
        idat_size: u32 = 584,
        crc: u32 = 588,
        palette: Ptr<PngColorStruct> = 592,
        num_palette: u16 = 600,
        num_palette_max: i32 = 604,
        num_trans: u16 = 608,
        compression: u8 = 610,
        filter: u8 = 611,
        interlaced: u8 = 612,
        pass: u8 = 613,
        do_filter: u8 = 614,
        color_type: u8 = 615,
        bit_depth: u8 = 616,
        usr_bit_depth: u8 = 617,
        pixel_depth: u8 = 618,
        channels: u8 = 619,
        usr_channels: u8 = 620,
        sig_bytes: u8 = 621,
        maximum_pixel_depth: u8 = 622,
        transformed_pixel_depth: u8 = 623,
        zstream_start: u8 = 624,
        filler: u16 = 626,
        background_gamma_type: u8 = 628,
        background_gamma: i32 = 632,
        background: PngColor16Struct = 636,
        background_1: PngColor16Struct = 646,
        output_flush_fn: Function = 656,
        flush_dist: u32 = 664,
        flush_rows: u32 = 668,
        gamma_shift: i32 = 672,
        screen_gamma: i32 = 676,
        gamma_table: Ptr<u8> = 680,
        gamma_16_table: Ptr<Ptr<u16>> = 688,
        gamma_from_1: Ptr<u8> = 696,
        gamma_to_1: Ptr<u8> = 704,
        gamma_16_from_1: Ptr<Ptr<u16>> = 712,
        gamma_16_to_1: Ptr<Ptr<u16>> = 720,
        sig_bit: PngColor8Struct = 728,
        shift: PngColor8Struct = 733,
        trans_alpha: Ptr<u8> = 744,
        trans_color: PngColor16Struct = 752,
        read_row_fn: Function = 768,
        write_row_fn: Function = 776,
        info_fn: Function = 784,
        row_fn: Function = 792,
        end_fn: Function = 800,
        save_buffer_ptr: Ptr<u8> = 808,
        save_buffer: Ptr<u8> = 816,
        current_buffer_ptr: Ptr<u8> = 824,
        current_buffer: Ptr<u8> = 832,
        push_length: u32 = 840,
        skip_length: u32 = 844,
        save_buffer_size: u64 = 848,
        save_buffer_max: u64 = 856,
        buffer_size: u64 = 864,
        current_buffer_size: u64 = 872,
        process_mode: i32 = 880,
        cur_palette: i32 = 884,
        palette_lookup: Ptr<u8> = 888,
        quantize_index: Ptr<u8> = 896,
        options: u32 = 904,
        time_buffer: i8 = 908,
        free_me: u32 = 940,
        user_chunk_ptr: Ptr<Void> = 944,
        read_user_chunk_fn: Function = 952,
        unknown_default: i32 = 960,
        num_chunk_list: u32 = 964,
        chunk_list: Ptr<u8> = 968,
        rgb_to_gray_status: u8 = 976,
        rgb_to_gray_coefficients_set: u8 = 977,
        rgb_to_gray_red_coeff: u16 = 978,
        rgb_to_gray_green_coeff: u16 = 980,
        riffled_palette: Ptr<u8> = 984,
        mng_features_permitted: u32 = 992,
        filter_type: u8 = 996,
        mem_ptr: Ptr<Void> = 1000,
        malloc_fn: Function = 1008,
        free_fn: Function = 1016,
        big_row_buf: Ptr<u8> = 1024,
        quantize_sort: Ptr<u8> = 1032,
        index_to_palette: Ptr<u8> = 1040,
        palette_to_index: Ptr<u8> = 1048,
        compression_type: u8 = 1056,
        user_width_max: u32 = 1060,
        user_height_max: u32 = 1064,
        user_chunk_cache_max: u32 = 1068,
        user_chunk_malloc_max: u64 = 1072,
        unknown_chunk: PngUnknownChunkT = 1080,
        old_big_row_buf_size: u64 = 1112,
        read_buffer: Ptr<u8> = 1120,
        read_buffer_size: u64 = 1128,
        IDAT_read_size: u32 = 1136,
        io_state: u32 = 1140,
        big_prev_row: Ptr<u8> = 1144,
        read_filter: Function = 1152,
        colorspace: PngColorspace = 1184,
    }
}

record! {
    /// `png_info_def`.
    PngInfoDef, PngInfoDefFields: 360 {
        width: u32 = 0,
        height: u32 = 4,
        valid: u32 = 8,
        rowbytes: u64 = 16,
        palette: Ptr<PngColorStruct> = 24,
        num_palette: u16 = 32,
        num_trans: u16 = 34,
        bit_depth: u8 = 36,
        color_type: u8 = 37,
        compression_type: u8 = 38,
        filter_type: u8 = 39,
        interlace_type: u8 = 40,
        channels: u8 = 41,
        pixel_depth: u8 = 42,
        spare_byte: u8 = 43,
        signature: u8 = 44,
        colorspace: PngColorspace = 52,
        iccp_name: Ptr<i8> = 128,
        iccp_profile: Ptr<u8> = 136,
        iccp_proflen: u32 = 144,
        num_text: i32 = 148,
        max_text: i32 = 152,
        text: Ptr<PngTextStruct> = 160,
        mod_time: PngTimeStruct = 168,
        sig_bit: PngColor8Struct = 176,
        trans_alpha: Ptr<u8> = 184,
        trans_color: PngColor16Struct = 192,
        background: PngColor16Struct = 202,
        x_offset: i32 = 212,
        y_offset: i32 = 216,
        offset_unit_type: u8 = 220,
        x_pixels_per_unit: u32 = 224,
        y_pixels_per_unit: u32 = 228,
        phys_unit_type: u8 = 232,
        num_exif: i32 = 236,
        exif: Ptr<u8> = 240,
        eXIf_buf: Ptr<u8> = 248,
        hist: Ptr<u16> = 256,
        pcal_purpose: Ptr<i8> = 264,
        pcal_X0: i32 = 272,
        pcal_X1: i32 = 276,
        pcal_units: Ptr<i8> = 280,
        pcal_params: Ptr<Ptr<i8>> = 288,
        pcal_type: u8 = 296,
        pcal_nparams: u8 = 297,
        free_me: u32 = 300,
        unknown_chunks: Ptr<PngUnknownChunkT> = 304,
        unknown_chunks_num: i32 = 312,
        splt_palettes: Ptr<PngSPLTStruct> = 320,
        splt_palettes_num: i32 = 328,
        scal_unit: u8 = 332,
        scal_s_width: Ptr<i8> = 336,
        scal_s_height: Ptr<i8> = 344,
        row_pointers: Ptr<Ptr<u8>> = 352,
    }
}

record! {
    /// `png_sRGB_checks`.
    PngSRGBChecks, PngSRGBChecksFields: 32 {
        adler: u32 = 0,
        crc: u32 = 4,
        length: u32 = 8,
        md5: u32 = 12,
        have_md5: u8 = 28,
        is_broken: u8 = 29,
        intent: u16 = 30,
    }
}

record! {
    /// `ct_data_s_fc`, of which one field is in use at a time.
    CtDataSFc, CtDataSFcFields: 2 {
        freq: u16 = 0,
        code: u16 = 0,
    }
}

record! {
    /// `ct_data_s_dl`, of which one field is in use at a time.
    CtDataSDl, CtDataSDlFields: 2 {
        dad: u16 = 0,
        len: u16 = 0,
    }
}

record! {
    /// `ct_data_s`.
    CtDataS, CtDataSFields: 4 {
        fc: CtDataSFc = 0,
        dl: CtDataSDl = 2,
    }
}

record! {
    /// `tree_desc_s`.
    TreeDescS, TreeDescSFields: 24 {
        dyn_tree: Ptr<CtDataS> = 0,
        max_code: i32 = 8,
        stat_desc: Ptr<StaticTreeDescS> = 16,
    }
}

record! {
    /// `internal_state`.
    InternalState, InternalStateFields: 5952 {
        strm: Ptr<ZStreamS> = 0,
        status: i32 = 8,
        pending_buf: Ptr<u8> = 16,
        pending_buf_size: u64 = 24,
        pending_out: Ptr<u8> = 32,
        pending: u64 = 40,
        wrap: i32 = 48,
        gzhead: Ptr<GzHeaderS> = 56,
        gzindex: u64 = 64,
        method: u8 = 72,
        last_flush: i32 = 76,
        w_size: u32 = 80,
        w_bits: u32 = 84,
        w_mask: u32 = 88,
        window: Ptr<u8> = 96,
        window_size: u64 = 104,
        prev: Ptr<u16> = 112,
        head: Ptr<u16> = 120,
        ins_h: u32 = 128,
        hash_size: u32 = 132,
        hash_bits: u32 = 136,
        hash_mask: u32 = 140,
        hash_shift: u32 = 144,
        block_start: i64 = 152,
        match_length: u32 = 160,
        prev_match: u32 = 164,
        match_available: i32 = 168,
        strstart: u32 = 172,
        match_start: u32 = 176,
        lookahead: u32 = 180,
        prev_length: u32 = 184,
        max_chain_length: u32 = 188,
        max_lazy_match: u32 = 192,
        level: i32 = 196,
        strategy: i32 = 200,
        good_match: u32 = 204,
        nice_match: i32 = 208,
        dyn_ltree: CtDataS = 212,
        dyn_dtree: CtDataS = 2504,
        bl_tree: CtDataS = 2748,
        l_desc: TreeDescS = 2904,
        d_desc: TreeDescS = 2928,
        bl_desc: TreeDescS = 2952,
        bl_count: u16 = 2976,
        heap: i32 = 3008,
        heap_len: i32 = 5300,
        heap_max: i32 = 5304,
        depth: u8 = 5308,
        sym_buf: Ptr<u8> = 5888,
        lit_bufsize: u32 = 5896,
        sym_next: u32 = 5900,
        sym_end: u32 = 5904,
        opt_len: u64 = 5912,
        static_len: u64 = 5920,
        matches: u32 = 5928,
        insert: u32 = 5932,
        bi_buf: u16 = 5936,
        bi_valid: i32 = 5940,
        high_water: u64 = 5944,
    }
}

record! {
    /// `config_s`.
    ConfigS, ConfigSFields: 16 {
        good_length: u16 = 0,
        max_lazy: u16 = 2,
        nice_length: u16 = 4,
        max_chain: u16 = 6,
        func: Function = 8,
    }
}

record! {
    /// `code`.
    Code, CodeFields: 4 {
        op: u8 = 0,
        bits: u8 = 1,
        val: u16 = 2,
    }
}

record! {
    /// `inflate_state`.
    InflateState, InflateStateFields: 7160 {
        strm: Ptr<ZStreamS> = 0,
        mode: u32 = 8,
        last: i32 = 12,
        wrap: i32 = 16,
        havedict: i32 = 20,
        flags: i32 = 24,
        dmax: u32 = 28,
        check: u64 = 32,
        total: u64 = 40,
        head: Ptr<GzHeaderS> = 48,
        wbits: u32 = 56,
        wsize: u32 = 60,
        whave: u32 = 64,
        wnext: u32 = 68,
        window: Ptr<u8> = 72,
        hold: u64 = 80,
        bits: u32 = 88,
        length: u32 = 92,
        offset: u32 = 96,
        extra: u32 = 100,
        lencode: Ptr<Code> = 104,
        distcode: Ptr<Code> = 112,
        lenbits: u32 = 120,
        distbits: u32 = 124,
        ncode: u32 = 128,
        nlen: u32 = 132,
        ndist: u32 = 136,
        have: u32 = 140,
        next: Ptr<Code> = 144,
        lens: u16 = 152,
        work: u16 = 792,
        codes: Code = 1368,
        sane: i32 = 7144,
        back: i32 = 7148,
        was: u32 = 7152,
    }
}

record! {
    /// `static_tree_desc_s`.
    StaticTreeDescS, StaticTreeDescSFields: 32 {
        static_tree: Ptr<CtDataS> = 0,
        extra_bits: Ptr<i32> = 8,
        extra_base: i32 = 16,
        elems: i32 = 20,
        max_length: i32 = 24,
    }
}

/// `TileMap`, whose insides nothing here looks at.
pub struct TileMap;

impl Stored for TileMap {
    const SIZE: usize = 1;
}

/// `TileCache`, whose insides nothing here looks at.
pub struct TileCache;

impl Stored for TileCache {
    const SIZE: usize = 1;
}

/// `TileCompositor`, whose insides nothing here looks at.
pub struct TileCompositor;

impl Stored for TileCompositor {
    const SIZE: usize = 1;
}
