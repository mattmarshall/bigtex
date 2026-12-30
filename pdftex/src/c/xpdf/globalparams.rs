//! From `GlobalParams`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    pub(crate) fn GlobalParams_new(&mut self, cfgFileName: Ptr<i8>) -> Ptr<GlobalParams> {
        let made: Ptr<GlobalParams> = self.external.c.memory.malloc(632).cast::<GlobalParams>();
        self.GlobalParams_init(made, cfgFileName);
        made
    }

    pub(crate) fn GlobalParams_setErrQuiet(&mut self, this: Ptr<GlobalParams>, errQuietA: i32) {
        self.external.c.memory.set(this.errQuiet(), errQuietA);
    }

    pub(crate) fn GlobalParams_drop(&mut self, this: Ptr<GlobalParams>) {
        let frame = self.external.c.memory.enter();
        let iter = self.external.c.memory.local::<Ptr<GHashIter>>(1);
        let key = self.external.c.memory.local::<Ptr<GString>>(1);
        let list = self.external.c.memory.local::<Ptr<GList>>(1);
        let _iter = self.external.c.memory.local::<Ptr<GHashIter>>(1);
        let _key = self.external.c.memory.local::<Ptr<GString>>(1);
        let _p = self.external.c.memory.local::<Ptr<Void>>(1);
        let _iter_2 = self.external.c.memory.local::<Ptr<GHashIter>>(1);
        let _key_2 = self.external.c.memory.local::<Ptr<GString>>(1);
        let _p_2 = self.external.c.memory.local::<Ptr<Void>>(1);
        let _iter_3 = self.external.c.memory.local::<Ptr<GHashIter>>(1);
        let _key_3 = self.external.c.memory.local::<Ptr<GString>>(1);
        let _p_3 = self.external.c.memory.local::<Ptr<Void>>(1);
        let _iter_4 = self.external.c.memory.local::<Ptr<GHashIter>>(1);
        let _key_4 = self.external.c.memory.local::<Ptr<GString>>(1);
        let _p_4 = self.external.c.memory.local::<Ptr<Void>>(1);
        let _iter_5 = self.external.c.memory.local::<Ptr<GHashIter>>(1);
        let _key_5 = self.external.c.memory.local::<Ptr<GString>>(1);
        let _p_5 = self.external.c.memory.local::<Ptr<Void>>(1);
        let _iter_6 = self.external.c.memory.local::<Ptr<GHashIter>>(1);
        let _key_6 = self.external.c.memory.local::<Ptr<GString>>(1);
        let _p_6 = self.external.c.memory.local::<Ptr<Void>>(1);
        let _iter_7 = self.external.c.memory.local::<Ptr<GHashIter>>(1);
        let _key_7 = self.external.c.memory.local::<Ptr<GString>>(1);
        let _p_7 = self.external.c.memory.local::<Ptr<Void>>(1);
        let _iter_8 = self.external.c.memory.local::<Ptr<GHashIter>>(1);
        let _key_8 = self.external.c.memory.local::<Ptr<GString>>(1);
        let _p_8 = self.external.c.memory.local::<Ptr<Void>>(1);
        let _iter_9 = self.external.c.memory.local::<Ptr<GHashIter>>(1);
        let _key_9 = self.external.c.memory.local::<Ptr<GString>>(1);
        let _p_9 = self.external.c.memory.local::<Ptr<Void>>(1);
        self.freeBuiltinFontTables();
        self.NameToCharCode_delete(self.external.c.memory.get(this.macRomanReverseMap()));
        self.GString_delete(self.external.c.memory.get(this.baseDir()));
        loop {
            let _hash: Ptr<GHash> = self.external.c.memory.get(this.configFileVars());
            {
                self.GHash_startIter(_hash, _iter);
                while self.GHash_getNext(_hash, _iter, _key, _p) != 0 {
                    self.GString_delete(self.external.c.memory.get(_p).cast::<GString>());
                }
                self.GHash_delete(_hash);
            }
            if !false {
                break;
            }
        }
        self.NameToCharCode_delete(self.external.c.memory.get(this.nameToUnicode()));
        loop {
            let _hash: Ptr<GHash> = self.external.c.memory.get(this.cidToUnicodes());
            {
                self.GHash_startIter(_hash, _iter_2);
                while self.GHash_getNext(_hash, _iter_2, _key_2, _p_2) != 0 {
                    self.GString_delete(self.external.c.memory.get(_p_2).cast::<GString>());
                }
                self.GHash_delete(_hash);
            }
            if !false {
                break;
            }
        }
        loop {
            let _hash: Ptr<GHash> = self.external.c.memory.get(this.unicodeToUnicodes());
            {
                self.GHash_startIter(_hash, _iter_3);
                while self.GHash_getNext(_hash, _iter_3, _key_3, _p_3) != 0 {
                    self.GString_delete(self.external.c.memory.get(_p_3).cast::<GString>());
                }
                self.GHash_delete(_hash);
            }
            if !false {
                break;
            }
        }
        loop {
            let _hash: Ptr<GHash> = self.external.c.memory.get(this.residentUnicodeMaps());
            {
                self.GHash_startIter(_hash, _iter_4);
                while self.GHash_getNext(_hash, _iter_4, _key_4, _p_4) != 0 {
                    self.UnicodeMap_delete(self.external.c.memory.get(_p_4).cast::<UnicodeMap>());
                }
                self.GHash_delete(_hash);
            }
            if !false {
                break;
            }
        }
        loop {
            let _hash: Ptr<GHash> = self.external.c.memory.get(this.unicodeMaps());
            {
                self.GHash_startIter(_hash, _iter_5);
                while self.GHash_getNext(_hash, _iter_5, _key_5, _p_5) != 0 {
                    self.GString_delete(self.external.c.memory.get(_p_5).cast::<GString>());
                }
                self.GHash_delete(_hash);
            }
            if !false {
                break;
            }
        }
        loop {
            let _list: Ptr<GList> = self.external.c.memory.get(this.toUnicodeDirs());
            {
                let mut _i: i32 = 0;
                _i = 0;
                while _i < self.GList_getLength(_list) {
                    let value = self.GList_get(_list, _i).cast::<GString>();
                    self.GString_delete(value);
                    _i += 1;
                }
                self.GList_delete(_list);
            }
            if !false {
                break;
            }
        }
        self.UnicodeRemapping_delete(self.external.c.memory.get(this.unicodeRemapping()));
        loop {
            let _hash: Ptr<GHash> = self.external.c.memory.get(this.fontFiles());
            {
                self.GHash_startIter(_hash, _iter_6);
                while self.GHash_getNext(_hash, _iter_6, _key_6, _p_6) != 0 {
                    self.GString_delete(self.external.c.memory.get(_p_6).cast::<GString>());
                }
                self.GHash_delete(_hash);
            }
            if !false {
                break;
            }
        }
        loop {
            let _list: Ptr<GList> = self.external.c.memory.get(this.fontDirs());
            {
                let mut _i: i32 = 0;
                _i = 0;
                while _i < self.GList_getLength(_list) {
                    let value_2 = self.GList_get(_list, _i).cast::<GString>();
                    self.GString_delete(value_2);
                    _i += 1;
                }
                self.GList_delete(_list);
            }
            if !false {
                break;
            }
        }
        loop {
            let _hash: Ptr<GHash> = self.external.c.memory.get(this.ccFontFiles());
            {
                self.GHash_startIter(_hash, _iter_7);
                while self.GHash_getNext(_hash, _iter_7, _key_7, _p_7) != 0 {
                    self.GString_delete(self.external.c.memory.get(_p_7).cast::<GString>());
                }
                self.GHash_delete(_hash);
            }
            if !false {
                break;
            }
        }
        loop {
            let _hash: Ptr<GHash> = self.external.c.memory.get(this.base14SysFonts());
            {
                self.GHash_startIter(_hash, _iter_8);
                while self.GHash_getNext(_hash, _iter_8, _key_8, _p_8) != 0 {
                    self.Base14FontInfo_delete(self.external.c.memory.get(_p_8).cast::<Base14FontInfo>());
                }
                self.GHash_delete(_hash);
            }
            if !false {
                break;
            }
        }
        self.SysFontList_delete(self.external.c.memory.get(this.sysFonts()));
        loop {
            let _hash: Ptr<GHash> = self.external.c.memory.get(this.psResidentFonts());
            {
                self.GHash_startIter(_hash, _iter_9);
                while self.GHash_getNext(_hash, _iter_9, _key_9, _p_9) != 0 {
                    self.GString_delete(self.external.c.memory.get(_p_9).cast::<GString>());
                }
                self.GHash_delete(_hash);
            }
            if !false {
                break;
            }
        }
        loop {
            let _list: Ptr<GList> = self.external.c.memory.get(this.psResidentFonts16());
            {
                let mut _i: i32 = 0;
                _i = 0;
                while _i < self.GList_getLength(_list) {
                    let value_3 = self.GList_get(_list, _i).cast::<PSFontParam16>();
                    self.PSFontParam16_delete(value_3);
                    _i += 1;
                }
                self.GList_delete(_list);
            }
            if !false {
                break;
            }
        }
        loop {
            let _list: Ptr<GList> = self.external.c.memory.get(this.psResidentFontsCC());
            {
                let mut _i: i32 = 0;
                _i = 0;
                while _i < self.GList_getLength(_list) {
                    let value_4 = self.GList_get(_list, _i).cast::<PSFontParam16>();
                    self.PSFontParam16_delete(value_4);
                    _i += 1;
                }
                self.GList_delete(_list);
            }
            if !false {
                break;
            }
        }
        self.GString_delete(self.external.c.memory.get(this.textEncoding()));
        self.GString_delete(self.external.c.memory.get(this.initialZoom()));
        self.GString_delete(self.external.c.memory.get(this.initialDisplayMode()));
        self.GString_delete(self.external.c.memory.get(this.initialSelectMode()));
        if !self.external.c.memory.get(this.paperColor()).is_null() {
            self.GString_delete(self.external.c.memory.get(this.paperColor()));
        }
        if !self.external.c.memory.get(this.matteColor()).is_null() {
            self.GString_delete(self.external.c.memory.get(this.matteColor()));
        }
        if !self.external.c.memory.get(this.fullScreenMatteColor()).is_null() {
            self.GString_delete(self.external.c.memory.get(this.fullScreenMatteColor()));
        }
        if !self.external.c.memory.get(this.selectionColor()).is_null() {
            self.GString_delete(self.external.c.memory.get(this.selectionColor()));
        }
        if !self.external.c.memory.get(this.launchCommand()).is_null() {
            self.GString_delete(self.external.c.memory.get(this.launchCommand()));
        }
        if !self.external.c.memory.get(this.movieCommand()).is_null() {
            self.GString_delete(self.external.c.memory.get(this.movieCommand()));
        }
        if !self.external.c.memory.get(this.defaultPrinter()).is_null() {
            self.GString_delete(self.external.c.memory.get(this.defaultPrinter()));
        }
        self.GHash_delete(self.external.c.memory.get(this.droppedFonts()));
        loop {
            let _list: Ptr<GList> = self.external.c.memory.get(this.keyBindings());
            {
                let mut _i: i32 = 0;
                _i = 0;
                while _i < self.GList_getLength(_list) {
                    let value_5 = self.GList_get(_list, _i).cast::<KeyBinding>();
                    self.KeyBinding_delete(value_5);
                    _i += 1;
                }
                self.GList_delete(_list);
            }
            if !false {
                break;
            }
        }
        loop {
            let _list: Ptr<GList> = self.external.c.memory.get(this.popupMenuCmds());
            {
                let mut _i: i32 = 0;
                _i = 0;
                while _i < self.GList_getLength(_list) {
                    let value_6 = self.GList_get(_list, _i).cast::<PopupMenuCmd>();
                    self.PopupMenuCmd_delete(value_6);
                    _i += 1;
                }
                self.GList_delete(_list);
            }
            if !false {
                break;
            }
        }
        self.GString_delete(self.external.c.memory.get(this.tabStateFile()));
        self.GString_delete(self.external.c.memory.get(this.debugLogFile()));
        self.GHash_startIter(self.external.c.memory.get(this.cMapDirs()), iter);
        while self.GHash_getNext(self.external.c.memory.get(this.cMapDirs()), iter, key, list.cast::<Ptr<Void>>()) != 0 {
            loop {
                let _list: Ptr<GList> = self.external.c.memory.get(list);
                {
                    let mut _i: i32 = 0;
                    _i = 0;
                    while _i < self.GList_getLength(_list) {
                        let value_7 = self.GList_get(_list, _i).cast::<GString>();
                        self.GString_delete(value_7);
                        _i += 1;
                    }
                    self.GList_delete(_list);
                }
                if !false {
                    break;
                }
            }
        }
        self.GHash_delete(self.external.c.memory.get(this.cMapDirs()));
        self.CharCodeToUnicodeCache_delete(self.external.c.memory.get(this.cidToUnicodeCache()));
        self.CharCodeToUnicodeCache_delete(self.external.c.memory.get(this.unicodeToUnicodeCache()));
        self.UnicodeMapCache_delete(self.external.c.memory.get(this.unicodeMapCache()));
        self.CMapCache_delete(self.external.c.memory.get(this.cMapCache()));
        self.external.c.memory.leave(frame);
    }

    fn GlobalParams_init(&mut self, this: Ptr<GlobalParams>, cfgFileName: Ptr<i8>) {
        let mut map: Ptr<UnicodeMap> = Ptr::null();
        let mut fileName: Ptr<GString> = Ptr::null();
        let mut f: Ptr<IoFile> = Ptr::null();
        let mut i: i32 = 0;
        self.initBuiltinFontTables();
        let value = self.NameToCharCode_new();
        self.external.c.memory.set(this.macRomanReverseMap(), value);
        i = 255;
        while i >= 0 {
            if !self.external.c.memory.get(self.external.c.macRomanEncoding.at(i)).is_null() {
                self.NameToCharCode_add(self.external.c.memory.get(this.macRomanReverseMap()), self.external.c.memory.get(self.external.c.macRomanEncoding.at(i)), i as u32);
            }
            i -= 1;
        }
        let value_2 = self.getHomeDir();
        let value_3 = self.appendToPath(value_2, c!(b".xpdf"));
        self.external.c.memory.set(this.baseDir(), value_3);
        let value_4 = self.GHash_new(1);
        self.external.c.memory.set(this.configFileVars(), value_4);
        self.GlobalParams_setDataDirVar(this);
        let value_5 = self.NameToCharCode_new();
        self.external.c.memory.set(this.nameToUnicode(), value_5);
        let value_6 = self.GHash_new(1);
        self.external.c.memory.set(this.cidToUnicodes(), value_6);
        let value_7 = self.GHash_new(1);
        self.external.c.memory.set(this.unicodeToUnicodes(), value_7);
        let value_8 = self.GHash_new(0);
        self.external.c.memory.set(this.residentUnicodeMaps(), value_8);
        let value_9 = self.GHash_new(1);
        self.external.c.memory.set(this.unicodeMaps(), value_9);
        let value_10 = self.GHash_new(1);
        self.external.c.memory.set(this.cMapDirs(), value_10);
        let value_11 = self.GList_new();
        self.external.c.memory.set(this.toUnicodeDirs(), value_11);
        let value_12 = self.UnicodeRemapping_new();
        self.external.c.memory.set(this.unicodeRemapping(), value_12);
        let value_13 = self.GHash_new(1);
        self.external.c.memory.set(this.fontFiles(), value_13);
        let value_14 = self.GList_new();
        self.external.c.memory.set(this.fontDirs(), value_14);
        let value_15 = self.GHash_new(1);
        self.external.c.memory.set(this.ccFontFiles(), value_15);
        let value_16 = self.GHash_new(1);
        self.external.c.memory.set(this.base14SysFonts(), value_16);
        let value_17 = self.SysFontList_new();
        self.external.c.memory.set(this.sysFonts(), value_17);
        self.external.c.memory.set(this.psPaperWidth(), 612);
        self.external.c.memory.set(this.psPaperHeight(), 792);
        self.external.c.memory.set(this.psImageableLLY(), 0);
        self.external.c.memory.set(this.psImageableLLX(), 0);
        self.external.c.memory.set(this.psImageableURX(), self.external.c.memory.get(this.psPaperWidth()));
        self.external.c.memory.set(this.psImageableURY(), self.external.c.memory.get(this.psPaperHeight()));
        self.external.c.memory.set(this.psCrop(), 1);
        self.external.c.memory.set(this.psUseCropBoxAsPage(), 0);
        self.external.c.memory.set(this.psExpandSmaller(), 0);
        self.external.c.memory.set(this.psShrinkLarger(), 1);
        self.external.c.memory.set(this.psCenter(), 1);
        self.external.c.memory.set(this.psDuplex(), 0);
        self.external.c.memory.set(this.psLevel(), 2);
        let value_18 = self.GHash_new(1);
        self.external.c.memory.set(this.psResidentFonts(), value_18);
        let value_19 = self.GList_new();
        self.external.c.memory.set(this.psResidentFonts16(), value_19);
        let value_20 = self.GList_new();
        self.external.c.memory.set(this.psResidentFontsCC(), value_20);
        self.external.c.memory.set(this.psEmbedType1(), 1);
        self.external.c.memory.set(this.psEmbedTrueType(), 1);
        self.external.c.memory.set(this.psEmbedCIDPostScript(), 1);
        self.external.c.memory.set(this.psEmbedCIDTrueType(), 1);
        self.external.c.memory.set(this.psFontPassthrough(), 0);
        self.external.c.memory.set(this.psPreload(), 0);
        self.external.c.memory.set(this.psOPI(), 0);
        self.external.c.memory.set(this.psASCIIHex(), 0);
        self.external.c.memory.set(this.psLZW(), 1);
        self.external.c.memory.set(this.psUncompressPreloadedImages(), 0);
        self.external.c.memory.set(this.psMinLineWidth(), 0.0);
        self.external.c.memory.set(this.psRasterResolution(), 300.0);
        self.external.c.memory.set(this.psRasterMono(), 0);
        self.external.c.memory.set(this.psRasterSliceSize(), 20000000);
        self.external.c.memory.set(this.psAlwaysRasterize(), 0);
        self.external.c.memory.set(this.psNeverRasterize(), 0);
        let value_21 = self.GString_new_2(self.external.c.GlobalParams_defaultTextEncoding);
        self.external.c.memory.set(this.textEncoding(), value_21);
        self.external.c.memory.set(this.textEOL(), 0);
        self.external.c.memory.set(this.textPageBreaks(), 1);
        self.external.c.memory.set(this.textKeepTinyChars(), 1);
        let value_22 = self.GString_new_2(c!(b"125"));
        self.external.c.memory.set(this.initialZoom(), value_22);
        self.external.c.memory.set(this.defaultFitZoom(), 0);
        let value_23 = self.GString_new_2(c!(b"continuous"));
        self.external.c.memory.set(this.initialDisplayMode(), value_23);
        self.external.c.memory.set(this.initialToolbarState(), 1);
        self.external.c.memory.set(this.initialSidebarState(), 1);
        self.external.c.memory.set(this.initialSidebarWidth(), 0);
        let value_24 = self.GString_new_2(c!(b"linear"));
        self.external.c.memory.set(this.initialSelectMode(), value_24);
        self.external.c.memory.set(this.maxTileWidth(), 1500);
        self.external.c.memory.set(this.maxTileHeight(), 1500);
        self.external.c.memory.set(this.tileCacheSize(), 10);
        self.external.c.memory.set(this.workerThreads(), 1);
        self.external.c.memory.set(this.enableFreeType(), 1);
        self.external.c.memory.set(this.disableFreeTypeHinting(), 0);
        self.external.c.memory.set(this.antialias(), 1);
        self.external.c.memory.set(this.vectorAntialias(), 1);
        self.external.c.memory.set(this.imageMaskAntialias(), 1);
        self.external.c.memory.set(this.antialiasPrinting(), 0);
        self.external.c.memory.set(this.strokeAdjust(), 1);
        self.external.c.memory.set(this.screenType(), 0);
        self.external.c.memory.set(this.screenSize(), -1);
        self.external.c.memory.set(this.screenDotRadius(), -1);
        self.external.c.memory.set(this.screenGamma(), 1.0);
        self.external.c.memory.set(this.screenBlackThreshold(), 0.0);
        self.external.c.memory.set(this.screenWhiteThreshold(), 1.0);
        self.external.c.memory.set(this.minLineWidth(), 0.0);
        self.external.c.memory.set(this.enablePathSimplification(), 0);
        self.external.c.memory.set(this.drawAnnotations(), 1);
        self.external.c.memory.set(this.drawFormFields(), 1);
        self.external.c.memory.set(this.enableXFA(), 1);
        self.external.c.memory.set(this.overprintPreview(), 0);
        let value_25 = self.GString_new_2(c!(b"#ffffff"));
        self.external.c.memory.set(this.paperColor(), value_25);
        let value_26 = self.GString_new_2(c!(b"#808080"));
        self.external.c.memory.set(this.matteColor(), value_26);
        let value_27 = self.GString_new_2(c!(b"#000000"));
        self.external.c.memory.set(this.fullScreenMatteColor(), value_27);
        let value_28 = self.GString_new_2(c!(b"#8080ff"));
        self.external.c.memory.set(this.selectionColor(), value_28);
        self.external.c.memory.set(this.reverseVideoInvertImages(), 0);
        self.external.c.memory.set(this.launchCommand(), Ptr::null());
        self.external.c.memory.set(this.movieCommand(), Ptr::null());
        self.external.c.memory.set(this.defaultPrinter(), Ptr::null());
        self.external.c.memory.set(this.mapNumericCharNames(), 1);
        self.external.c.memory.set(this.mapUnknownCharNames(), 0);
        self.external.c.memory.set(this.mapExtTrueTypeFontsViaUnicode(), 1);
        self.external.c.memory.set(this.useTrueTypeUnicodeMapping(), 0);
        let value_29 = self.GHash_new(1);
        self.external.c.memory.set(this.droppedFonts(), value_29);
        self.GlobalParams_createDefaultKeyBindings(this);
        let value_30 = self.GList_new();
        self.external.c.memory.set(this.popupMenuCmds(), value_30);
        let value_31 = self.getHomeDir();
        let value_32 = self.appendToPath(value_31, c!(b".xpdf.tab-state"));
        self.external.c.memory.set(this.tabStateFile(), value_32);
        self.external.c.memory.set(this.savePageNumbers(), 1);
        self.external.c.memory.set(this.printCommands(), 0);
        self.external.c.memory.set(this.printStatusInfo(), 0);
        self.external.c.memory.set(this.errQuiet(), 0);
        self.external.c.memory.set(this.debugLogFile(), Ptr::null());
        let value_33 = self.CharCodeToUnicodeCache_new(4);
        self.external.c.memory.set(this.cidToUnicodeCache(), value_33);
        let value_34 = self.CharCodeToUnicodeCache_new(4);
        self.external.c.memory.set(this.unicodeToUnicodeCache(), value_34);
        let value_35 = self.UnicodeMapCache_new();
        self.external.c.memory.set(this.unicodeMapCache(), value_35);
        let value_36 = self.CMapCache_new();
        self.external.c.memory.set(this.cMapCache(), value_36);
        i = 0;
        while !self.external.c.memory.get(self.external.c.nameToUnicodeTab.at(i).name()).is_null() {
            self.NameToCharCode_add(self.external.c.memory.get(this.nameToUnicode()), self.external.c.memory.get(self.external.c.nameToUnicodeTab.at(i).name()), self.external.c.memory.get(self.external.c.nameToUnicodeTab.at(i).u()));
            i += 1;
        }
        map = self.UnicodeMap_new(c!(b"Latin1"), 0, self.external.c.latin1UnicodeMapRanges, 60);
        let value_37 = self.UnicodeMap_getEncodingName(map);
        self.GHash_add(self.external.c.memory.get(this.residentUnicodeMaps()), value_37, map.cast::<Void>());
        map = self.UnicodeMap_new(c!(b"ASCII7"), 0, self.external.c.ascii7UnicodeMapRanges, 132);
        let value_38 = self.UnicodeMap_getEncodingName(map);
        self.GHash_add(self.external.c.memory.get(this.residentUnicodeMaps()), value_38, map.cast::<Void>());
        map = self.UnicodeMap_new(c!(b"Symbol"), 0, self.external.c.symbolUnicodeMapRanges, 121);
        let value_39 = self.UnicodeMap_getEncodingName(map);
        self.GHash_add(self.external.c.memory.get(this.residentUnicodeMaps()), value_39, map.cast::<Void>());
        map = self.UnicodeMap_new(c!(b"ZapfDingbats"), 0, self.external.c.zapfDingbatsUnicodeMapRanges, 30);
        let value_40 = self.UnicodeMap_getEncodingName(map);
        self.GHash_add(self.external.c.memory.get(this.residentUnicodeMaps()), value_40, map.cast::<Void>());
        map = self.UnicodeMap_new_2(c!(b"UTF-8"), 1, MAP_UTF8);
        let value_41 = self.UnicodeMap_getEncodingName(map);
        self.GHash_add(self.external.c.memory.get(this.residentUnicodeMaps()), value_41, map.cast::<Void>());
        map = self.UnicodeMap_new_2(c!(b"UCS-2"), 1, MAP_UCS2);
        let value_42 = self.UnicodeMap_getEncodingName(map);
        self.GHash_add(self.external.c.memory.get(this.residentUnicodeMaps()), value_42, map.cast::<Void>());
        f = Ptr::null();
        fileName = Ptr::null();
        if !cfgFileName.is_null() && self.external.c.memory.get(cfgFileName) != 0 {

        }
    }

    fn NameToCharCode_delete(&mut self, object: Ptr<NameToCharCode>) {
        if !object.is_null() {
            self.NameToCharCode_drop(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    pub(crate) fn UnicodeMap_delete(&mut self, object: Ptr<UnicodeMap>) {
        if !object.is_null() {
            self.UnicodeMap_drop(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    fn UnicodeRemapping_delete(&mut self, object: Ptr<UnicodeRemapping>) {
        if !object.is_null() {
            self.UnicodeRemapping_drop(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    fn Base14FontInfo_delete(&mut self, object: Ptr<Base14FontInfo>) {
        if !object.is_null() {
            self.Base14FontInfo_drop(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    fn SysFontList_delete(&mut self, object: Ptr<SysFontList>) {
        if !object.is_null() {
            self.SysFontList_drop(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    fn UnicodeMapCache_delete(&mut self, object: Ptr<UnicodeMapCache>) {
        if !object.is_null() {
            self.UnicodeMapCache_drop(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    fn GlobalParams_setDataDirVar(&mut self, this: Ptr<GlobalParams>) {
        let mut dir: Ptr<GString> = Ptr::null();
        dir = self.GString_new_2(c!(b"./data"));
        let value = self.GString_new_2(c!(b"DATADIR"));
        self.GHash_add(self.external.c.memory.get(this.configFileVars()), value, dir.cast::<Void>());
    }

    fn SysFontList_new(&mut self) -> Ptr<SysFontList> {
        let made: Ptr<SysFontList> = self.external.c.memory.malloc(8).cast::<SysFontList>();
        self.SysFontList_init(made);
        made
    }

    fn GlobalParams_createDefaultKeyBindings(&mut self, this: Ptr<GlobalParams>) {
        let value = self.GList_new();
        self.external.c.memory.set(this.keyBindings(), value);
        let value_2 = self.KeyBinding_new(8193, 0, 0, c!(b"startSelection")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_2);
        let value_3 = self.KeyBinding_new(8193, 1, 0, c!(b"startExtendedSelection")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_3);
        let value_4 = self.KeyBinding_new(8449, 0, 0, c!(b"endSelection")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_4);
        let value_5 = self.KeyBinding_new(8449, 1, 0, c!(b"endSelection")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_5);
        let value_6 = self.KeyBinding_new(8961, 0, 0, c!(b"selectWord")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_6);
        let value_7 = self.KeyBinding_new(9217, 0, 0, c!(b"selectLine")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_7);
        let value_8 = self.KeyBinding_new(8705, 0, 0, c!(b"followLinkNoSel")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_8);
        let value_9 = self.KeyBinding_new(8706, 0, 16, c!(b"followLinkInNewTab")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_9);
        let value_10 = self.KeyBinding_new(8194, 0, 0, c!(b"startPan")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_10);
        let value_11 = self.KeyBinding_new(8450, 0, 0, c!(b"endPan")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_11);
        let value_12 = self.KeyBinding_new(8195, 0, 0, c!(b"postPopupMenu")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_12);
        let value_13 = self.KeyBinding_new(8196, 0, 0, c!(b"scrollUpPrevPage(16)")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_13);
        let value_14 = self.KeyBinding_new(8197, 0, 0, c!(b"scrollDownNextPage(16)")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_14);
        let value_15 = self.KeyBinding_new(8198, 0, 0, c!(b"scrollLeft(16)")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_15);
        let value_16 = self.KeyBinding_new(8199, 0, 0, c!(b"scrollRight(16)")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_16);
        let value_17 = self.KeyBinding_new(8196, 2, 0, c!(b"zoomIn")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_17);
        let value_18 = self.KeyBinding_new(8197, 2, 0, c!(b"zoomOut")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_18);
        let value_19 = self.KeyBinding_new(b'o' as i32, 2, 0, c!(b"open")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_19);
        let value_20 = self.KeyBinding_new(b'r' as i32, 2, 0, c!(b"reload")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_20);
        let value_21 = self.KeyBinding_new(b'f' as i32, 2, 0, c!(b"find")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_21);
        let value_22 = self.KeyBinding_new(b'g' as i32, 2, 0, c!(b"findNext")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_22);
        let value_23 = self.KeyBinding_new(b'c' as i32, 2, 0, c!(b"copy")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_23);
        let value_24 = self.KeyBinding_new(b'p' as i32, 2, 0, c!(b"print")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_24);
        let value_25 = self.KeyBinding_new(b'0' as i32, 2, 0, c!(b"zoomPercent(125)")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_25);
        let value_26 = self.KeyBinding_new(b'+' as i32, 2, 0, c!(b"zoomIn")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_26);
        let value_27 = self.KeyBinding_new(b'=' as i32, 2, 0, c!(b"zoomIn")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_27);
        let value_28 = self.KeyBinding_new(b'-' as i32, 2, 0, c!(b"zoomOut")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_28);
        let value_29 = self.KeyBinding_new(b's' as i32, 2, 0, c!(b"saveAs")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_29);
        let value_30 = self.KeyBinding_new(b't' as i32, 2, 0, c!(b"newTab")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_30);
        let value_31 = self.KeyBinding_new(b'n' as i32, 2, 0, c!(b"newWindow")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_31);
        let value_32 = self.KeyBinding_new(b'w' as i32, 2, 0, c!(b"closeTabOrQuit")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_32);
        let value_33 = self.KeyBinding_new(b'l' as i32, 2, 0, c!(b"toggleFullScreenMode")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_33);
        let value_34 = self.KeyBinding_new(b'q' as i32, 2, 0, c!(b"quit")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_34);
        let value_35 = self.KeyBinding_new(4096, 2, 0, c!(b"nextTab")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_35);
        let value_36 = self.KeyBinding_new(4096, 3, 0, c!(b"prevTab")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_36);
        let value_37 = self.KeyBinding_new(b'?' as i32, 2, 0, c!(b"help")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_37);
        let value_38 = self.KeyBinding_new(4107, 4, 0, c!(b"goBackward")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_38);
        let value_39 = self.KeyBinding_new(4108, 4, 0, c!(b"goForward")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_39);
        let value_40 = self.KeyBinding_new(4103, 2, 0, c!(b"gotoPage(1)")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_40);
        let value_41 = self.KeyBinding_new(4103, 0, 0, c!(b"scrollToTopLeft")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_41);
        let value_42 = self.KeyBinding_new(4104, 2, 0, c!(b"gotoLastPage")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_42);
        let value_43 = self.KeyBinding_new(4104, 0, 0, c!(b"scrollToBottomRight")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_43);
        let value_44 = self.KeyBinding_new(4105, 0, 0, c!(b"pageUp")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_44);
        let value_45 = self.KeyBinding_new(4106, 0, 0, c!(b"pageDown")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_45);
        let value_46 = self.KeyBinding_new(4105, 2, 0, c!(b"prevPage")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_46);
        let value_47 = self.KeyBinding_new(4106, 2, 0, c!(b"nextPage")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_47);
        let value_48 = self.KeyBinding_new(4105, 2, 256, c!(b"prevPageNoScroll")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_48);
        let value_49 = self.KeyBinding_new(4106, 2, 256, c!(b"nextPageNoScroll")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_49);
        let value_50 = self.KeyBinding_new(4100, 0, 1, c!(b"windowMode")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_50);
        let value_51 = self.KeyBinding_new(4107, 0, 0, c!(b"scrollLeft(16)")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_51);
        let value_52 = self.KeyBinding_new(4108, 0, 0, c!(b"scrollRight(16)")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_52);
        let value_53 = self.KeyBinding_new(4109, 0, 0, c!(b"scrollUp(16)")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_53);
        let value_54 = self.KeyBinding_new(4110, 0, 0, c!(b"scrollDown(16)")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_54);
        let value_55 = self.KeyBinding_new(4109, 2, 0, c!(b"prevPage")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_55);
        let value_56 = self.KeyBinding_new(4110, 2, 0, c!(b"nextPage")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_56);
        let value_57 = self.KeyBinding_new(4109, 2, 256, c!(b"prevPageNoScroll")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_57);
        let value_58 = self.KeyBinding_new(4110, 2, 256, c!(b"nextPageNoScroll")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_58);
        let value_59 = self.KeyBinding_new(b' ' as i32, 0, 0, c!(b"pageDown")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_59);
        let value_60 = self.KeyBinding_new(b'g' as i32, 0, 0, c!(b"focusToPageNum")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_60);
        let value_61 = self.KeyBinding_new(b'z' as i32, 0, 0, c!(b"zoomFitPage")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_61);
        let value_62 = self.KeyBinding_new(b'w' as i32, 0, 0, c!(b"zoomFitWidth")).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.keyBindings()), value_62);
    }

    fn UnicodeMap_getEncodingName(&mut self, this: Ptr<UnicodeMap>) -> Ptr<GString> {
        self.external.c.memory.get(this.encodingName())
    }

    pub(crate) fn GlobalParams_getErrQuiet(&mut self, this: Ptr<GlobalParams>) -> i32 {
        self.external.c.memory.get(this.errQuiet())
    }

    fn Base14FontInfo_drop(&mut self, this: Ptr<Base14FontInfo>) {
        self.GString_delete(self.external.c.memory.get(this.fileName()));
    }

    fn SysFontList_drop(&mut self, this: Ptr<SysFontList>) {
        loop {
            let _list: Ptr<GList> = self.external.c.memory.get(this.fonts());
            {
                let mut _i: i32 = 0;
                _i = 0;
                while _i < self.GList_getLength(_list) {
                    let value = self.GList_get(_list, _i).cast::<SysFontInfo>();
                    self.SysFontInfo_delete(value);
                    _i += 1;
                }
                self.GList_delete(_list);
            }
            if !false {
                break;
            }
        }
    }

    pub(crate) fn PSFontParam16_drop(&mut self, this: Ptr<PSFontParam16>) {
        self.GString_delete(self.external.c.memory.get(this.name()));
        self.GString_delete(self.external.c.memory.get(this.psFontName()));
        self.GString_delete(self.external.c.memory.get(this.encoding()));
    }

    pub(crate) fn KeyBinding_drop(&mut self, this: Ptr<KeyBinding>) {
        loop {
            let _list: Ptr<GList> = self.external.c.memory.get(this.cmds());
            {
                let mut _i: i32 = 0;
                _i = 0;
                while _i < self.GList_getLength(_list) {
                    let value = self.GList_get(_list, _i).cast::<GString>();
                    self.GString_delete(value);
                    _i += 1;
                }
                self.GList_delete(_list);
            }
            if !false {
                break;
            }
        }
    }

    pub(crate) fn PopupMenuCmd_drop(&mut self, this: Ptr<PopupMenuCmd>) {
        self.GString_delete(self.external.c.memory.get(this.label()));
        loop {
            let _list: Ptr<GList> = self.external.c.memory.get(this.cmds());
            {
                let mut _i: i32 = 0;
                _i = 0;
                while _i < self.GList_getLength(_list) {
                    let value = self.GList_get(_list, _i).cast::<GString>();
                    self.GString_delete(value);
                    _i += 1;
                }
                self.GList_delete(_list);
            }
            if !false {
                break;
            }
        }
    }

    fn SysFontList_init(&mut self, this: Ptr<SysFontList>) {
        let value = self.GList_new();
        self.external.c.memory.set(this.fonts(), value);
    }

    fn KeyBinding_new(&mut self, codeA: i32, modsA: i32, contextA: i32, cmd0: Ptr<i8>) -> Ptr<KeyBinding> {
        let made: Ptr<KeyBinding> = self.external.c.memory.malloc(24).cast::<KeyBinding>();
        self.KeyBinding_init(made, codeA, modsA, contextA, cmd0);
        made
    }

    fn SysFontInfo_delete(&mut self, object: Ptr<SysFontInfo>) {
        if !object.is_null() {
            self.SysFontInfo_drop(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    fn KeyBinding_init(&mut self, this: Ptr<KeyBinding>, codeA: i32, modsA: i32, contextA: i32, cmd0: Ptr<i8>) {
        self.external.c.memory.set(this.code(), codeA);
        self.external.c.memory.set(this.mods(), modsA);
        self.external.c.memory.set(this.context(), contextA);
        let value = self.GList_new();
        self.external.c.memory.set(this.cmds(), value);
        let value_2 = self.GString_new_2(cmd0).cast::<Void>();
        self.GList_append(self.external.c.memory.get(this.cmds()), value_2);
    }

    fn SysFontInfo_drop(&mut self, this: Ptr<SysFontInfo>) {
        self.GString_delete(self.external.c.memory.get(this.name()));
        self.GString_delete(self.external.c.memory.get(this.path()));
    }

    pub(crate) fn GlobalParams_mapNameToUnicode(&mut self, this: Ptr<GlobalParams>, charName: Ptr<i8>) -> u32 {
        self.NameToCharCode_lookup(self.external.c.memory.get(this.nameToUnicode()), charName)
    }

    pub(crate) fn GlobalParams_getMapNumericCharNames(&mut self, this: Ptr<GlobalParams>) -> i32 {
        let mut map: i32 = 0;
        map = self.external.c.memory.get(this.mapNumericCharNames());
        map
    }

    pub(crate) fn GlobalParams_getMapUnknownCharNames(&mut self, this: Ptr<GlobalParams>) -> i32 {
        let mut map: i32 = 0;
        map = self.external.c.memory.get(this.mapUnknownCharNames());
        map
    }

    pub(crate) fn GlobalParams_getUnicodeToUnicode(&mut self, this: Ptr<GlobalParams>, fontName: Ptr<GString>) -> Ptr<CharCodeToUnicode> {
        let frame = self.external.c.memory.enter();
        let iter = self.external.c.memory.local::<Ptr<GHashIter>>(1);
        let fontPattern = self.external.c.memory.local::<Ptr<GString>>(1);
        let fileName = self.external.c.memory.local::<Ptr<GString>>(1);
        let mut ctu: Ptr<CharCodeToUnicode> = Ptr::null();
        self.external.c.memory.set(fileName, Ptr::null());
        self.GHash_startIter(self.external.c.memory.get(this.unicodeToUnicodes()), iter);
        while self.GHash_getNext(self.external.c.memory.get(this.unicodeToUnicodes()), iter, fontPattern, fileName.cast::<Ptr<Void>>()) != 0 {
            let value = self.GString_getCString(fontName);
            let value_2 = self.GString_getCString(self.external.c.memory.get(fontPattern));
            if !self.external.c.memory.strstr(value, value_2).is_null() {
                self.GHash_killIter(self.external.c.memory.get(this.unicodeToUnicodes()), iter);
                break;
            }
            self.external.c.memory.set(fileName, Ptr::null());
        }
        if !self.external.c.memory.get(fileName).is_null() {
            ctu = self.CharCodeToUnicodeCache_getCharCodeToUnicode(self.external.c.memory.get(this.unicodeToUnicodeCache()), self.external.c.memory.get(fileName));
            if ctu.is_null() {
                ctu = self.CharCodeToUnicode_parseUnicodeToUnicode(self.external.c.memory.get(fileName));
                if !ctu.is_null() {
                    self.CharCodeToUnicodeCache_add(self.external.c.memory.get(this.unicodeToUnicodeCache()), ctu);
                }
            }
        } else {
            ctu = Ptr::null();
        }
        let result = ctu;
        self.external.c.memory.leave(frame);
        result
    }

    pub(crate) fn GlobalParams_getUseTrueTypeUnicodeMapping(&mut self, this: Ptr<GlobalParams>) -> i32 {
        let mut use_: i32 = 0;
        use_ = self.external.c.memory.get(this.useTrueTypeUnicodeMapping());
        use_
    }

    pub(crate) fn GlobalParams_getCIDToUnicode(&mut self, this: Ptr<GlobalParams>, collection: Ptr<GString>) -> Ptr<CharCodeToUnicode> {
        let mut fileName: Ptr<GString> = Ptr::null();
        let mut ctu: Ptr<CharCodeToUnicode> = Ptr::null();
        ctu = self.CharCodeToUnicodeCache_getCharCodeToUnicode(self.external.c.memory.get(this.cidToUnicodeCache()), collection);
        if ctu.is_null() {
            fileName = self.GHash_lookup(self.external.c.memory.get(this.cidToUnicodes()), collection).cast::<GString>();
            if !fileName.is_null() && {
                ctu = self.CharCodeToUnicode_parseCIDToUnicode(fileName, collection);
                !ctu.is_null()
            } {
                self.CharCodeToUnicodeCache_add(self.external.c.memory.get(this.cidToUnicodeCache()), ctu);
            }
        }
        ctu
    }

    pub(crate) fn GlobalParams_getCMap(&mut self, this: Ptr<GlobalParams>, collection: Ptr<GString>, cMapName: Ptr<GString>) -> Ptr<CMap> {
        let mut cMap: Ptr<CMap> = Ptr::null();
        cMap = self.CMapCache_getCMap(self.external.c.memory.get(this.cMapCache()), collection, cMapName);
        cMap
    }

    pub(crate) fn GlobalParams_getEnableXFA(&mut self, this: Ptr<GlobalParams>) -> i32 {
        let mut xfa: i32 = 0;
        xfa = self.external.c.memory.get(this.enableXFA());
        xfa
    }

    pub(crate) fn GlobalParams_findToUnicodeFile(&mut self, this: Ptr<GlobalParams>, name: Ptr<GString>) -> Ptr<IoFile> {
        let mut dir: Ptr<GString> = Ptr::null();
        let mut fileName: Ptr<GString> = Ptr::null();
        let mut f: Ptr<IoFile> = Ptr::null();
        let mut i: i32 = 0;
        i = 0;
        while i < self.GList_getLength(self.external.c.memory.get(this.toUnicodeDirs())) {
            dir = self.GList_get(self.external.c.memory.get(this.toUnicodeDirs()), i).cast::<GString>();
            let value = self.GString_copy(dir);
            let value_2 = self.GString_getCString(name);
            fileName = self.appendToPath(value, value_2);
            let value_3 = self.GString_getCString(fileName);
            f = self.openFile(value_3, c!(b"r"));
            self.GString_delete(fileName);
            if !f.is_null() {
                return f;
            }
            i += 1;
        }
        Ptr::null()
    }

    pub(crate) fn GlobalParams_findCMapFile(&mut self, this: Ptr<GlobalParams>, collection: Ptr<GString>, cMapName: Ptr<GString>) -> Ptr<IoFile> {
        let mut list: Ptr<GList> = Ptr::null();
        let mut dir: Ptr<GString> = Ptr::null();
        let mut fileName: Ptr<GString> = Ptr::null();
        let mut f: Ptr<IoFile> = Ptr::null();
        let mut i: i32 = 0;
        list = self.GHash_lookup(self.external.c.memory.get(this.cMapDirs()), collection).cast::<GList>();
        if list.is_null() {
            return Ptr::null();
        }
        i = 0;
        while i < self.GList_getLength(list) {
            dir = self.GList_get(list, i).cast::<GString>();
            let value = self.GString_copy(dir);
            let value_2 = self.GString_getCString(cMapName);
            fileName = self.appendToPath(value, value_2);
            let value_3 = self.GString_getCString(fileName);
            f = self.openFile(value_3, c!(b"r"));
            self.GString_delete(fileName);
            if !f.is_null() {
                return f;
            }
            i += 1;
        }
        Ptr::null()
    }
}
