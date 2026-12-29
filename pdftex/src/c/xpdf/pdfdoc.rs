//! From `PDFDoc`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    pub(crate) fn PDFDoc_new(&mut self, fileNameA: Ptr<GString>, ownerPassword: Ptr<GString>, userPassword: Ptr<GString>, coreA: Ptr<PDFCore>) -> Ptr<PDFDoc> {
        let made: Ptr<PDFDoc> = self.external.c.memory.malloc(80).cast::<PDFDoc>();
        self.PDFDoc_init(made, fileNameA, ownerPassword, userPassword, coreA);
        made
    }

    pub(crate) fn Parser_delete(&mut self, object: Ptr<Parser>) {
        if !object.is_null() {
            self.Parser_drop(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    pub(crate) fn PDFDoc_drop(&mut self, this: Ptr<PDFDoc>) {
        if !self.external.c.memory.get(this.optContent()).is_null() {
            self.OptionalContent_delete(self.external.c.memory.get(this.optContent()));
        }
        if !self.external.c.memory.get(this.outline()).is_null() {
            self.Outline_delete(self.external.c.memory.get(this.outline()));
        }
        if !self.external.c.memory.get(this.catalog()).is_null() {
            self.Catalog_delete(self.external.c.memory.get(this.catalog()));
        }
        if !self.external.c.memory.get(this.xref()).is_null() {
            self.XRef_delete(self.external.c.memory.get(this.xref()));
        }
        if !self.external.c.memory.get(this.str()).is_null() {
            self.BaseStream_delete(self.external.c.memory.get(this.str()));
        }
        if !self.external.c.memory.get(this.file()).is_null() {
            self.external.c.memory.fclose(self.external.c.memory.get(this.file()));
        }
        if !self.external.c.memory.get(this.fileName()).is_null() {
            self.GString_delete(self.external.c.memory.get(this.fileName()));
        }
    }

    fn PDFDoc_init(&mut self, this: Ptr<PDFDoc>, fileNameA: Ptr<GString>, ownerPassword: Ptr<GString>, userPassword: Ptr<GString>, coreA: Ptr<PDFCore>) {
        let frame = self.external.c.memory.enter();
        let obj = self.external.c.memory.local::<Object>(1);
        self.Object_init(obj);
        let mut fileName1: Ptr<GString> = Ptr::null();
        let mut fileName2: Ptr<GString> = Ptr::null();
        self.PDFDoc_init_4(this, coreA);
        self.external.c.memory.set(this.fileName(), fileNameA);
        fileName1 = self.external.c.memory.get(this.fileName());
        fileName2 = Ptr::null();
        let value = self.GString_getCString(fileName1);
        let value_2 = self.external.c.memory.fopen(value, c!(b"rb"));
        self.external.c.memory.set(this.file(), value_2);
        if value_2.is_null() {
            fileName2 = self.GString_copy(self.external.c.memory.get(this.fileName()));
            self.GString_lowerCase(fileName2);
            let value_3 = self.GString_getCString(fileName2);
            let value_4 = self.external.c.memory.fopen(value_3, c!(b"rb"));
            self.external.c.memory.set(this.file(), value_4);
            if value_4.is_null() {
                self.GString_upperCase(fileName2);
                let value_5 = self.GString_getCString(fileName2);
                let value_6 = self.external.c.memory.fopen(value_5, c!(b"rb"));
                self.external.c.memory.set(this.file(), value_6);
                if value_6.is_null() {
                    self.c_error(4, -1, c!(b"Couldn't open file '{0:t}'"), &[self.external.c.memory.get(this.fileName()).into()]);
                    self.GString_delete(fileName2);
                    self.external.c.memory.set(this.errCode(), 1);
                    self.external.c.memory.leave(frame);
                    return;
                }
            }
            self.GString_delete(fileName2);
        }
        self.Object_initNull(obj);
        let value_7 = self.FileStream_new(self.external.c.memory.get(this.file()), 0, 0, 0, obj).cast::<BaseStream>();
        self.external.c.memory.set(this.str(), value_7);
        let value_8 = self.PDFDoc_setup(this, ownerPassword, userPassword);
        self.external.c.memory.set(this.ok(), value_8);
        self.external.c.memory.leave(frame);
    }

    pub(crate) fn Parser_getPos(&mut self, this: Ptr<Parser>) -> i64 {
        self.Lexer_getPos(self.external.c.memory.get(this.lexer()))
    }

    fn PDFDoc_init_4(&mut self, this: Ptr<PDFDoc>, coreA: Ptr<PDFCore>) {
        self.external.c.memory.set(this.ok(), 0);
        self.external.c.memory.set(this.errCode(), 0);
        self.external.c.memory.set(this.core(), coreA);
        self.external.c.memory.set(this.file(), Ptr::null());
        self.external.c.memory.set(this.str(), Ptr::null());
        self.external.c.memory.set(this.xref(), Ptr::null());
        self.external.c.memory.set(this.catalog(), Ptr::null());
        self.external.c.memory.set(this.outline(), Ptr::null());
        self.external.c.memory.set(this.optContent(), Ptr::null());
    }

    fn PDFDoc_setup(&mut self, this: Ptr<PDFDoc>, ownerPassword: Ptr<GString>, userPassword: Ptr<GString>) -> i32 {
        self.Stream_reset_virtual(self.external.c.memory.get(this.str()).cast::<Stream>());
        self.PDFDoc_checkHeader(this);
        if self.PDFDoc_setup2(this, ownerPassword, userPassword, 0) == 0 {
            if self.external.c.memory.get(this.errCode()) == 3 || self.external.c.memory.get(this.errCode()) == 2 {
                self.c_error(0, -1, c!(b"PDF file is damaged - attempting to reconstruct xref table..."), &[]);
                if self.PDFDoc_setup2(this, ownerPassword, userPassword, 1) == 0 {
                    return 0;
                }
            } else {
                return 0;
            }
        }
        let value = self.Catalog_getOutline(self.external.c.memory.get(this.catalog()));
        let value_2 = self.Outline_new(value, self.external.c.memory.get(this.xref()));
        self.external.c.memory.set(this.outline(), value_2);
        let value_3 = self.OptionalContent_new(this);
        self.external.c.memory.set(this.optContent(), value_3);
        1
    }

    fn PDFDoc_checkHeader(&mut self, this: Ptr<PDFDoc>) {
        let frame = self.external.c.memory.enter();
        let hdrBuf = self.external.c.memory.local::<i8>(1025);
        let mut p: Ptr<i8> = Ptr::null();
        let mut i: i32 = 0;
        self.external.c.memory.set(this.pdfVersion(), 0.0);
        self.external.c.memory.memset(hdrBuf.cast::<Void>(), 0, 1025);
        self.Stream_getBlock_virtual(self.external.c.memory.get(this.str()).cast::<Stream>(), hdrBuf, 1024);
        i = 0;
        'repeat: while i < 1019 {
            if self.external.c.memory.strncmp(hdrBuf.at(i), c!(b"%PDF-"), 5) == 0 {
                break 'repeat;
            }
            i += 1;
        }
        if i >= 1019 {
            self.c_error(0, -1, c!(b"May not be a PDF file (continuing anyway)"), &[]);
            self.external.c.memory.leave(frame);
            return;
        }
        self.BaseStream_moveStart_virtual(self.external.c.memory.get(this.str()), i);
        p = self.external.c.memory.strtok(hdrBuf.at(i + 5), c!(b" \t\n\r"));
        if p.is_null() {
            self.c_error(0, -1, c!(b"May not be a PDF file (continuing anyway)"), &[]);
            self.external.c.memory.leave(frame);
            return;
        }
        let value = self.external.c.memory.atof(p);
        self.external.c.memory.set(this.pdfVersion(), value);
        if !(self.external.c.memory.get(hdrBuf.at(i + 5)) as i32 >= b'0' as i32 && (self.external.c.memory.get(hdrBuf.at(i + 5)) as i32) <= b'9' as i32) || self.external.c.memory.get(this.pdfVersion()) > 2.0 + 1.0E-4 {
            self.c_error(0, -1, c!(b"PDF version {0:s} -- xpdf supports version {1:s} (continuing anyway)"), &[p.into(), c!(b"2.0").into()]);
        }
        self.external.c.memory.leave(frame);
    }

    fn PDFDoc_setup2(&mut self, this: Ptr<PDFDoc>, ownerPassword: Ptr<GString>, userPassword: Ptr<GString>, repairXRef: i32) -> i32 {
        let value = self.XRef_new(self.external.c.memory.get(this.str()), repairXRef);
        self.external.c.memory.set(this.xref(), value);
        if self.XRef_isOk(self.external.c.memory.get(this.xref())) == 0 {
            self.c_error(1, -1, c!(b"Couldn't read xref table"), &[]);
            let value_2 = self.XRef_getErrorCode(self.external.c.memory.get(this.xref()));
            self.external.c.memory.set(this.errCode(), value_2);
            self.XRef_delete(self.external.c.memory.get(this.xref()));
            self.external.c.memory.set(this.xref(), Ptr::null());
            return 0;
        }
        if self.PDFDoc_checkEncryption(this, ownerPassword, userPassword) == 0 {
            self.external.c.memory.set(this.errCode(), 4);
            self.XRef_delete(self.external.c.memory.get(this.xref()));
            self.external.c.memory.set(this.xref(), Ptr::null());
            return 0;
        }
        let value_3 = self.Catalog_new(this);
        self.external.c.memory.set(this.catalog(), value_3);
        if self.Catalog_isOk(self.external.c.memory.get(this.catalog())) == 0 {
            self.c_error(1, -1, c!(b"Couldn't read page catalog"), &[]);
            self.external.c.memory.set(this.errCode(), 2);
            self.Catalog_delete(self.external.c.memory.get(this.catalog()));
            self.external.c.memory.set(this.catalog(), Ptr::null());
            self.XRef_delete(self.external.c.memory.get(this.xref()));
            self.external.c.memory.set(this.xref(), Ptr::null());
            return 0;
        }
        1
    }

    fn PDFDoc_checkEncryption(&mut self, this: Ptr<PDFDoc>, ownerPassword: Ptr<GString>, userPassword: Ptr<GString>) -> i32 {
        let frame = self.external.c.memory.enter();
        let encrypt = self.external.c.memory.local::<Object>(1);
        self.Object_init(encrypt);
        let mut encrypted: i32 = 0;
        let mut secHdlr: Ptr<SecurityHandler> = Ptr::null();
        let mut ret: i32 = 0;
        let value = self.XRef_getTrailerDict(self.external.c.memory.get(this.xref()));
        self.Object_dictLookup(value, c!(b"Encrypt"), encrypt, 0);
        encrypted = self.Object_isDict(encrypt);
        if encrypted != 0 {
            secHdlr = self.SecurityHandler_make(this, encrypt);
            if !secHdlr.is_null() {
                if self.SecurityHandler_isUnencrypted_virtual(secHdlr) != 0 {
                    ret = 1;
                } else if self.SecurityHandler_checkEncryption(secHdlr, ownerPassword, userPassword) != 0 {
                    let value_2 = self.SecurityHandler_getPermissionFlags_virtual(secHdlr);
                    let value_3 = self.SecurityHandler_getOwnerPasswordOk_virtual(secHdlr);
                    let value_4 = self.SecurityHandler_getFileKey_virtual(secHdlr);
                    let value_5 = self.SecurityHandler_getFileKeyLength_virtual(secHdlr);
                    let value_6 = self.SecurityHandler_getEncVersion_virtual(secHdlr);
                    let value_7 = self.SecurityHandler_getEncAlgorithm_virtual(secHdlr);
                    self.XRef_setEncryption(self.external.c.memory.get(this.xref()), value_2, value_3, value_4, value_5, value_6, value_7);
                    ret = 1;
                } else {
                    ret = 0;
                }
                self.SecurityHandler_delete(secHdlr);
            } else {
                ret = 0;
            }
        } else {
            ret = 1;
        }
        self.Object_free(encrypt);
        let result = ret;
        self.external.c.memory.leave(frame);
        result
    }

    fn SecurityHandler_delete(&mut self, object: Ptr<SecurityHandler>) {
        if !object.is_null() {
            self.SecurityHandler_drop_virtual(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    fn StandardSecurityHandler_getPermissionFlags(&mut self, this: Ptr<StandardSecurityHandler>) -> i32 {
        self.external.c.memory.get(this.permFlags())
    }

    fn StandardSecurityHandler_getOwnerPasswordOk(&mut self, this: Ptr<StandardSecurityHandler>) -> i32 {
        self.external.c.memory.get(this.ownerPasswordOk())
    }

    fn StandardSecurityHandler_getFileKey(&mut self, this: Ptr<StandardSecurityHandler>) -> Ptr<u8> {
        this.fileKey()
    }

    fn StandardSecurityHandler_getFileKeyLength(&mut self, this: Ptr<StandardSecurityHandler>) -> i32 {
        self.external.c.memory.get(this.fileKeyLength())
    }

    fn StandardSecurityHandler_getEncVersion(&mut self, this: Ptr<StandardSecurityHandler>) -> i32 {
        self.external.c.memory.get(this.encVersion())
    }

    fn StandardSecurityHandler_getEncAlgorithm(&mut self, this: Ptr<StandardSecurityHandler>) -> u32 {
        self.external.c.memory.get(this.encAlgorithm())
    }

    fn SecurityHandler_isUnencrypted(&mut self, this: Ptr<SecurityHandler>) -> i32 {
        0
    }

    fn SecurityHandler_isUnencrypted_virtual(&mut self, this: Ptr<SecurityHandler>) -> i32 {
        match self.external.c.memory.get(this.class()) {
            96 => {
                return self.StandardSecurityHandler_isUnencrypted(this.cast::<StandardSecurityHandler>());
            }
            95 => {
                return self.SecurityHandler_isUnencrypted(this);
            }
            _ => {}
        }
        unreachable!("C gives this no value")
    }

    fn SecurityHandler_getPermissionFlags_virtual(&mut self, this: Ptr<SecurityHandler>) -> i32 {
        match self.external.c.memory.get(this.class()) {
            96 => {
                return self.StandardSecurityHandler_getPermissionFlags(this.cast::<StandardSecurityHandler>());
            }
            _ => {}
        }
        unreachable!("C gives this no value")
    }

    fn SecurityHandler_getOwnerPasswordOk_virtual(&mut self, this: Ptr<SecurityHandler>) -> i32 {
        match self.external.c.memory.get(this.class()) {
            96 => {
                return self.StandardSecurityHandler_getOwnerPasswordOk(this.cast::<StandardSecurityHandler>());
            }
            _ => {}
        }
        unreachable!("C gives this no value")
    }

    fn SecurityHandler_getFileKey_virtual(&mut self, this: Ptr<SecurityHandler>) -> Ptr<u8> {
        match self.external.c.memory.get(this.class()) {
            96 => {
                return self.StandardSecurityHandler_getFileKey(this.cast::<StandardSecurityHandler>());
            }
            _ => {}
        }
        unreachable!("C gives this no value")
    }

    fn SecurityHandler_getFileKeyLength_virtual(&mut self, this: Ptr<SecurityHandler>) -> i32 {
        match self.external.c.memory.get(this.class()) {
            96 => {
                return self.StandardSecurityHandler_getFileKeyLength(this.cast::<StandardSecurityHandler>());
            }
            _ => {}
        }
        unreachable!("C gives this no value")
    }

    fn SecurityHandler_getEncVersion_virtual(&mut self, this: Ptr<SecurityHandler>) -> i32 {
        match self.external.c.memory.get(this.class()) {
            96 => {
                return self.StandardSecurityHandler_getEncVersion(this.cast::<StandardSecurityHandler>());
            }
            _ => {}
        }
        unreachable!("C gives this no value")
    }

    fn SecurityHandler_getEncAlgorithm_virtual(&mut self, this: Ptr<SecurityHandler>) -> u32 {
        match self.external.c.memory.get(this.class()) {
            96 => {
                return self.StandardSecurityHandler_getEncAlgorithm(this.cast::<StandardSecurityHandler>());
            }
            _ => {}
        }
        unreachable!("C gives this no value")
    }

    pub(crate) fn SecurityHandler_makeAuthData_virtual(&mut self, this: Ptr<SecurityHandler>, a1: Ptr<GString>, a2: Ptr<GString>) -> Ptr<Void> {
        match self.external.c.memory.get(this.class()) {
            96 => {
                return self.StandardSecurityHandler_makeAuthData(this.cast::<StandardSecurityHandler>(), a1, a2);
            }
            _ => {}
        }
        unreachable!("C gives this no value")
    }

    pub(crate) fn SecurityHandler_authorize_virtual(&mut self, this: Ptr<SecurityHandler>, a1: Ptr<Void>) -> i32 {
        match self.external.c.memory.get(this.class()) {
            96 => {
                return self.StandardSecurityHandler_authorize(this.cast::<StandardSecurityHandler>(), a1);
            }
            _ => {}
        }
        unreachable!("C gives this no value")
    }

    pub(crate) fn SecurityHandler_freeAuthData_virtual(&mut self, this: Ptr<SecurityHandler>, a1: Ptr<Void>) {
        match self.external.c.memory.get(this.class()) {
            96 => {
                self.StandardSecurityHandler_freeAuthData(this.cast::<StandardSecurityHandler>(), a1);
            }
            _ => {}
        }
    }

    pub(crate) fn SecurityHandler_getAuthData_virtual(&mut self, this: Ptr<SecurityHandler>) -> Ptr<Void> {
        match self.external.c.memory.get(this.class()) {
            96 => {
                return self.StandardSecurityHandler_getAuthData(this.cast::<StandardSecurityHandler>());
            }
            _ => {}
        }
        unreachable!("C gives this no value")
    }

    fn SecurityHandler_drop_virtual(&mut self, this: Ptr<SecurityHandler>) {
        match self.external.c.memory.get(this.class()) {
            96 => {
                self.StandardSecurityHandler_drop(this.cast::<StandardSecurityHandler>());
            }
            95 => {
                self.SecurityHandler_drop(this);
            }
            _ => {}
        }
    }
}
