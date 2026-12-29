//! From `SecurityHandler`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    pub(crate) fn SecurityHandler_make(&mut self, docA: Ptr<PDFDoc>, encryptDictA: Ptr<Object>) -> Ptr<SecurityHandler> {
        let frame = self.external.c.memory.enter();
        let filterObj = self.external.c.memory.local::<Object>(1);
        self.Object_init(filterObj);
        let mut secHdlr: Ptr<SecurityHandler> = Ptr::null();
        self.Object_dictLookup(encryptDictA, c!(b"Filter"), filterObj, 0);
        if self.Object_isName_2(filterObj, c!(b"Standard")) != 0 {
            secHdlr = self.StandardSecurityHandler_new(docA, encryptDictA).cast::<SecurityHandler>();
        } else if self.Object_isName(filterObj) != 0 {
            let value = self.Object_getName(filterObj);
            self.c_error(1, -1, c!(b"Couldn't find the '{0:s}' security handler"), &[value.into()]);
            secHdlr = Ptr::null();
        } else {
            self.c_error(1, -1, c!(b"Missing or invalid 'Filter' entry in encryption dictionary"), &[]);
            secHdlr = Ptr::null();
        }
        self.Object_free(filterObj);
        let result = secHdlr;
        self.external.c.memory.leave(frame);
        result
    }

    pub(crate) fn SecurityHandler_checkEncryption(&mut self, this: Ptr<SecurityHandler>, ownerPassword: Ptr<GString>, userPassword: Ptr<GString>) -> i32 {
        let mut authData: Ptr<Void> = Ptr::null();
        let mut ok: i32 = 0;
        let mut i: i32 = 0;
        if !ownerPassword.is_null() || !userPassword.is_null() {
            authData = self.SecurityHandler_makeAuthData_virtual(this, ownerPassword, userPassword);
        } else {
            authData = Ptr::null();
        }
        ok = self.SecurityHandler_authorize_virtual(this, authData);
        if !authData.is_null() {
            self.SecurityHandler_freeAuthData_virtual(this, authData);
        }
        i = 0;
        'repeat: while ok == 0 && i < 3 {
            authData = self.SecurityHandler_getAuthData_virtual(this);
            if authData.is_null() {
                break 'repeat;
            }
            ok = self.SecurityHandler_authorize_virtual(this, authData);
            if !authData.is_null() {
                self.SecurityHandler_freeAuthData_virtual(this, authData);
            }
            i += 1;
        }
        if ok == 0 {
            self.c_error(3, -1, c!(b"Incorrect password"), &[]);
        }
        ok
    }

    pub(crate) fn StandardSecurityHandler_isUnencrypted(&mut self, this: Ptr<StandardSecurityHandler>) -> i32 {
        i32::from(self.external.c.memory.get(this.encVersion()) == -1 && self.external.c.memory.get(this.encRevision()) == -1)
    }

    fn StandardSecurityHandler_new(&mut self, docA: Ptr<PDFDoc>, encryptDictA: Ptr<Object>) -> Ptr<StandardSecurityHandler> {
        let made: Ptr<StandardSecurityHandler> = self.external.c.memory.malloc(128).cast::<StandardSecurityHandler>();
        self.StandardSecurityHandler_init(made, docA, encryptDictA);
        made
    }

    pub(crate) fn StandardSecurityHandler_makeAuthData(&mut self, this: Ptr<StandardSecurityHandler>, ownerPassword: Ptr<GString>, userPassword: Ptr<GString>) -> Ptr<Void> {
        let value = if !ownerPassword.is_null() { self.GString_copy(ownerPassword) } else { Ptr::null() };
        let value_2 = if !userPassword.is_null() { self.GString_copy(userPassword) } else { Ptr::null() };
        self.StandardAuthData_new(value, value_2).cast::<Void>()
    }

    pub(crate) fn StandardSecurityHandler_authorize(&mut self, this: Ptr<StandardSecurityHandler>, authData: Ptr<Void>) -> i32 {
        let mut ownerPassword: Ptr<GString> = Ptr::null();
        let mut userPassword: Ptr<GString> = Ptr::null();
        if self.external.c.memory.get(this.ok()) == 0 {
            return 0;
        }
        if !authData.is_null() {
            ownerPassword = self.external.c.memory.get(authData.cast::<StandardAuthData>().ownerPassword());
            userPassword = self.external.c.memory.get(authData.cast::<StandardAuthData>().userPassword());
        } else {
            ownerPassword = Ptr::null();
            userPassword = Ptr::null();
        }
        if self.Decrypt_makeFileKey(self.external.c.memory.get(this.encVersion()), self.external.c.memory.get(this.encRevision()), self.external.c.memory.get(this.fileKeyLength()), self.external.c.memory.get(this.ownerKey()), self.external.c.memory.get(this.userKey()), self.external.c.memory.get(this.ownerEnc()), self.external.c.memory.get(this.userEnc()), self.external.c.memory.get(this.permFlags()), self.external.c.memory.get(this.fileID()), ownerPassword, userPassword, this.fileKey(), self.external.c.memory.get(this.encryptMetadata()), this.ownerPasswordOk()) == 0 {
            return 0;
        }
        1
    }

    pub(crate) fn StandardSecurityHandler_freeAuthData(&mut self, this: Ptr<StandardSecurityHandler>, authData: Ptr<Void>) {
        self.StandardAuthData_delete(authData.cast::<StandardAuthData>());
    }

    pub(crate) fn StandardSecurityHandler_getAuthData(&mut self, this: Ptr<StandardSecurityHandler>) -> Ptr<Void> {
        let mut core: Ptr<PDFCore> = Ptr::null();
        let mut password: Ptr<GString> = Ptr::null();
        core = self.PDFDoc_getCore(self.external.c.memory.get(this.cast::<SecurityHandler>().doc()));
        if core.is_null() || {
            password = self.PDFCore_getPassword_virtual(core);
            password.is_null()
        } {
            return Ptr::null();
        }
        let value = self.GString_copy(password);
        self.StandardAuthData_new(password, value).cast::<Void>()
    }

    pub(crate) fn StandardSecurityHandler_drop(&mut self, this: Ptr<StandardSecurityHandler>) {
        self.external.c.memory.set(this.cast::<SecurityHandler>().class(), 96);
        if !self.external.c.memory.get(this.fileID()).is_null() {
            self.GString_delete(self.external.c.memory.get(this.fileID()));
        }
        if !self.external.c.memory.get(this.ownerKey()).is_null() {
            self.GString_delete(self.external.c.memory.get(this.ownerKey()));
        }
        if !self.external.c.memory.get(this.userKey()).is_null() {
            self.GString_delete(self.external.c.memory.get(this.userKey()));
        }
        if !self.external.c.memory.get(this.ownerEnc()).is_null() {
            self.GString_delete(self.external.c.memory.get(this.ownerEnc()));
        }
        if !self.external.c.memory.get(this.userEnc()).is_null() {
            self.GString_delete(self.external.c.memory.get(this.userEnc()));
        }
        self.SecurityHandler_drop(this.cast::<SecurityHandler>());
    }

    fn StandardSecurityHandler_init(&mut self, this: Ptr<StandardSecurityHandler>, docA: Ptr<PDFDoc>, encryptDictA: Ptr<Object>) {
        let frame = self.external.c.memory.enter();
        let versionObj = self.external.c.memory.local::<Object>(1);
        let revisionObj = self.external.c.memory.local::<Object>(1);
        let lengthObj = self.external.c.memory.local::<Object>(1);
        let ownerKeyObj = self.external.c.memory.local::<Object>(1);
        let userKeyObj = self.external.c.memory.local::<Object>(1);
        let ownerEncObj = self.external.c.memory.local::<Object>(1);
        let userEncObj = self.external.c.memory.local::<Object>(1);
        let permObj = self.external.c.memory.local::<Object>(1);
        let fileIDObj = self.external.c.memory.local::<Object>(1);
        let fileIDObj1 = self.external.c.memory.local::<Object>(1);
        let cryptFiltersObj = self.external.c.memory.local::<Object>(1);
        let streamFilterObj = self.external.c.memory.local::<Object>(1);
        let stringFilterObj = self.external.c.memory.local::<Object>(1);
        let cryptFilterObj = self.external.c.memory.local::<Object>(1);
        let cfmObj = self.external.c.memory.local::<Object>(1);
        let cfLengthObj = self.external.c.memory.local::<Object>(1);
        let encryptMetadataObj = self.external.c.memory.local::<Object>(1);
        self.SecurityHandler_init(this.cast::<SecurityHandler>(), docA);
        self.external.c.memory.set(this.cast::<SecurityHandler>().class(), 96);
        self.Object_init(versionObj);
        self.Object_init(revisionObj);
        self.Object_init(lengthObj);
        self.Object_init(ownerKeyObj);
        self.Object_init(userKeyObj);
        self.Object_init(ownerEncObj);
        self.Object_init(userEncObj);
        self.Object_init(permObj);
        self.Object_init(fileIDObj);
        self.Object_init(fileIDObj1);
        self.Object_init(cryptFiltersObj);
        self.Object_init(streamFilterObj);
        self.Object_init(stringFilterObj);
        self.Object_init(cryptFilterObj);
        self.Object_init(cfmObj);
        self.Object_init(cfLengthObj);
        self.Object_init(encryptMetadataObj);
        self.external.c.memory.set(this.ok(), 0);
        self.external.c.memory.set(this.fileID(), Ptr::null());
        self.external.c.memory.set(this.ownerKey(), Ptr::null());
        self.external.c.memory.set(this.userKey(), Ptr::null());
        self.external.c.memory.set(this.ownerEnc(), Ptr::null());
        self.external.c.memory.set(this.userEnc(), Ptr::null());
        self.external.c.memory.set(this.fileKeyLength(), 0);
        self.Object_dictLookup(encryptDictA, c!(b"V"), versionObj, 0);
        self.Object_dictLookup(encryptDictA, c!(b"R"), revisionObj, 0);
        self.Object_dictLookup(encryptDictA, c!(b"Length"), lengthObj, 0);
        self.Object_dictLookup(encryptDictA, c!(b"O"), ownerKeyObj, 0);
        self.Object_dictLookup(encryptDictA, c!(b"U"), userKeyObj, 0);
        self.Object_dictLookup(encryptDictA, c!(b"OE"), ownerEncObj, 0);
        self.Object_dictLookup(encryptDictA, c!(b"UE"), userEncObj, 0);
        self.Object_dictLookup(encryptDictA, c!(b"P"), permObj, 0);
        let value = self.PDFDoc_getXRef(self.external.c.memory.get(this.cast::<SecurityHandler>().doc()));
        let value_2 = self.XRef_getTrailerDict(value);
        self.Object_dictLookup(value_2, c!(b"ID"), fileIDObj, 0);
        'done: {
            if self.Object_isInt(versionObj) == 0 || self.Object_isInt(revisionObj) == 0 || self.Object_isInt(permObj) == 0 || self.Object_isString(ownerKeyObj) == 0 || self.Object_isString(userKeyObj) == 0 {
                self.c_error(1, -1, c!(b"Invalid encryption parameters"), &[]);
                break 'done;
            }
            let value_3 = self.Object_getInt(versionObj);
            self.external.c.memory.set(this.encVersion(), value_3);
            let value_4 = self.Object_getInt(revisionObj);
            self.external.c.memory.set(this.encRevision(), value_4);
            self.external.c.memory.set(this.encAlgorithm(), 0);
            if self.external.c.memory.get(this.encRevision()) == 2 || self.Object_isInt(lengthObj) == 0 {
                self.external.c.memory.set(this.fileKeyLength(), 5);
            } else {
                let value_5 = self.Object_getInt(lengthObj) / 8;
                self.external.c.memory.set(this.fileKeyLength(), value_5);
            }
            self.external.c.memory.set(this.encryptMetadata(), 1);
            if (self.external.c.memory.get(this.encVersion()) == 4 || self.external.c.memory.get(this.encVersion()) == 5) && (self.external.c.memory.get(this.encRevision()) == 4 || self.external.c.memory.get(this.encRevision()) == 5 || self.external.c.memory.get(this.encRevision()) == 6) {
                self.Object_dictLookup(encryptDictA, c!(b"CF"), cryptFiltersObj, 0);
                self.Object_dictLookup(encryptDictA, c!(b"StmF"), streamFilterObj, 0);
                self.Object_dictLookup(encryptDictA, c!(b"StrF"), stringFilterObj, 0);
                if self.Object_isDict(cryptFiltersObj) != 0 && self.Object_isName(streamFilterObj) != 0 && self.Object_isName(stringFilterObj) != 0 && {
                    let value_6 = self.Object_getName(streamFilterObj);
                    let value_7 = self.Object_getName(stringFilterObj);
                    self.external.c.memory.strcmp(value_6, value_7) == 0
                } {
                    let value_8 = self.Object_getName(streamFilterObj);
                    if self.external.c.memory.strcmp(value_8, c!(b"Identity")) == 0 {
                        self.Object_free(stringFilterObj);
                        self.Object_free(streamFilterObj);
                        self.Object_free(cryptFiltersObj);
                        break 'done;
                    }
                    let value_9 = self.Object_getName(streamFilterObj);
                    let value_10 = self.Object_dictLookup(cryptFiltersObj, value_9, cryptFilterObj, 0);
                    if self.Object_isDict(value_10) != 0 {
                        self.Object_dictLookup(cryptFilterObj, c!(b"CFM"), cfmObj, 0);
                        if self.Object_isName_2(cfmObj, c!(b"V2")) != 0 {
                            let value_11 = self.Object_dictLookup(cryptFilterObj, c!(b"Length"), cfLengthObj, 0);
                            if self.Object_isInt(value_11) != 0 {
                                let value_12 = self.Object_getInt(cfLengthObj);
                                self.external.c.memory.set(this.fileKeyLength(), value_12);
                            }
                            self.Object_free(cfLengthObj);
                            self.external.c.memory.set(this.encVersion(), 2);
                            self.external.c.memory.set(this.encRevision(), 3);
                        } else if self.Object_isName_2(cfmObj, c!(b"AESV2")) != 0 {
                            let value_13 = self.Object_dictLookup(cryptFilterObj, c!(b"Length"), cfLengthObj, 0);
                            if self.Object_isInt(value_13) != 0 {
                                let value_14 = self.Object_getInt(cfLengthObj);
                                self.external.c.memory.set(this.fileKeyLength(), value_14);
                            }
                            self.Object_free(cfLengthObj);
                            self.external.c.memory.set(this.encVersion(), 2);
                            self.external.c.memory.set(this.encRevision(), 3);
                            self.external.c.memory.set(this.encAlgorithm(), 1);
                        } else if self.Object_isName_2(cfmObj, c!(b"AESV3")) != 0 {
                            let value_15 = self.Object_dictLookup(cryptFilterObj, c!(b"Length"), cfLengthObj, 0);
                            if self.Object_isInt(value_15) != 0 {
                                let value_16 = self.Object_getInt(cfLengthObj);
                                self.external.c.memory.set(this.fileKeyLength(), value_16);
                            }
                            self.Object_free(cfLengthObj);
                            self.external.c.memory.set(this.encVersion(), 5);
                            if self.external.c.memory.get(this.encRevision()) != 5 && self.external.c.memory.get(this.encRevision()) != 6 {
                                self.external.c.memory.set(this.encRevision(), 6);
                            }
                            self.external.c.memory.set(this.encAlgorithm(), 2);
                            self.external.c.memory.set(this.fileKeyLength(), 32);
                        }
                        self.Object_free(cfmObj);
                    }
                    self.Object_free(cryptFilterObj);
                }
                self.Object_free(stringFilterObj);
                self.Object_free(streamFilterObj);
                self.Object_free(cryptFiltersObj);
                let value_17 = self.Object_dictLookup(encryptDictA, c!(b"EncryptMetadata"), encryptMetadataObj, 0);
                if self.Object_isBool(value_17) != 0 {
                    let value_18 = self.Object_getBool(encryptMetadataObj);
                    self.external.c.memory.set(this.encryptMetadata(), value_18);
                }
                self.Object_free(encryptMetadataObj);
            }
            if self.external.c.memory.get(this.encRevision()) <= 4 {
                let value_19 = self.Object_getString(ownerKeyObj);
                if self.GString_getLength(value_19) != 32 || {
                    let value_20 = self.Object_getString(userKeyObj);
                    self.GString_getLength(value_20) != 32
                } {
                    self.c_error(1, -1, c!(b"Invalid encryption key length"), &[]);
                }
            } else if self.external.c.memory.get(this.encRevision()) <= 6 {
                let value_21 = self.Object_getString(ownerKeyObj);
                if self.GString_getLength(value_21) < 48 || {
                    let value_22 = self.Object_getString(userKeyObj);
                    self.GString_getLength(value_22) < 48
                } || self.Object_isString(ownerEncObj) == 0 || {
                    let value_23 = self.Object_getString(ownerEncObj);
                    self.GString_getLength(value_23) != 32
                } || self.Object_isString(userEncObj) == 0 || {
                    let value_24 = self.Object_getString(userEncObj);
                    self.GString_getLength(value_24) != 32
                } {
                    self.c_error(1, -1, c!(b"Invalid encryption key length"), &[]);
                    break 'done;
                }
            }
            let value_25 = self.Object_getInt(permObj);
            self.external.c.memory.set(this.permFlags(), value_25);
            let value_26 = self.Object_getString(ownerKeyObj);
            let value_27 = self.GString_copy(value_26);
            self.external.c.memory.set(this.ownerKey(), value_27);
            let value_28 = self.Object_getString(userKeyObj);
            let value_29 = self.GString_copy(value_28);
            self.external.c.memory.set(this.userKey(), value_29);
            if self.external.c.memory.get(this.encRevision()) <= 4 {
                while self.GString_getLength(self.external.c.memory.get(this.ownerKey())) < 32 {
                    self.GString_append(self.external.c.memory.get(this.ownerKey()), 0);
                }
                while self.GString_getLength(self.external.c.memory.get(this.userKey())) < 32 {
                    self.GString_append(self.external.c.memory.get(this.userKey()), 0);
                }
            }
            if self.external.c.memory.get(this.encVersion()) >= 1 && self.external.c.memory.get(this.encVersion()) <= 2 && self.external.c.memory.get(this.encRevision()) >= 2 && self.external.c.memory.get(this.encRevision()) <= 3 {
                if self.Object_isArray(fileIDObj) != 0 {
                    let value_30 = self.Object_arrayGet(fileIDObj, 0, fileIDObj1, 0);
                    if self.Object_isString(value_30) != 0 {
                        let value_31 = self.Object_getString(fileIDObj1);
                        let value_32 = self.GString_copy(value_31);
                        self.external.c.memory.set(this.fileID(), value_32);
                    } else {
                        let value_33 = self.GString_new();
                        self.external.c.memory.set(this.fileID(), value_33);
                    }
                    self.Object_free(fileIDObj1);
                } else {
                    let value_34 = self.GString_new();
                    self.external.c.memory.set(this.fileID(), value_34);
                }
                if self.external.c.memory.get(this.fileKeyLength()) > 16 || self.external.c.memory.get(this.fileKeyLength()) <= 0 {
                    self.external.c.memory.set(this.fileKeyLength(), 16);
                }
                self.external.c.memory.set(this.ok(), 1);
            } else if self.external.c.memory.get(this.encVersion()) == 5 && (self.external.c.memory.get(this.encRevision()) == 5 || self.external.c.memory.get(this.encRevision()) == 6) {
                let value_35 = self.GString_new();
                self.external.c.memory.set(this.fileID(), value_35);
                let value_36 = self.Object_getString(ownerEncObj);
                let value_37 = self.GString_copy(value_36);
                self.external.c.memory.set(this.ownerEnc(), value_37);
                let value_38 = self.Object_getString(userEncObj);
                let value_39 = self.GString_copy(value_38);
                self.external.c.memory.set(this.userEnc(), value_39);
                if self.external.c.memory.get(this.fileKeyLength()) > 32 || self.external.c.memory.get(this.fileKeyLength()) <= 0 {
                    self.external.c.memory.set(this.fileKeyLength(), 32);
                }
                self.external.c.memory.set(this.ok(), 1);
            } else {
                self.c_error(6, -1, c!(b"Unsupported version/revision ({0:d}/{1:d}) of Standard security handler"), &[self.external.c.memory.get(this.encVersion()).into(), self.external.c.memory.get(this.encRevision()).into()]);
            }
        }
        self.Object_free(fileIDObj);
        self.Object_free(permObj);
        self.Object_free(userEncObj);
        self.Object_free(ownerEncObj);
        self.Object_free(userKeyObj);
        self.Object_free(ownerKeyObj);
        self.Object_free(lengthObj);
        self.Object_free(revisionObj);
        self.Object_free(versionObj);
        self.external.c.memory.leave(frame);
    }

    fn StandardAuthData_new(&mut self, ownerPasswordA: Ptr<GString>, userPasswordA: Ptr<GString>) -> Ptr<StandardAuthData> {
        let made: Ptr<StandardAuthData> = self.external.c.memory.malloc(16).cast::<StandardAuthData>();
        self.StandardAuthData_init(made, ownerPasswordA, userPasswordA);
        made
    }

    fn StandardAuthData_delete(&mut self, object: Ptr<StandardAuthData>) {
        if !object.is_null() {
            self.StandardAuthData_drop(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    pub(crate) fn SecurityHandler_drop(&mut self, this: Ptr<SecurityHandler>) {
        self.external.c.memory.set(this.class(), 95);
    }

    fn SecurityHandler_init(&mut self, this: Ptr<SecurityHandler>, docA: Ptr<PDFDoc>) {
        self.external.c.memory.set(this.class(), 95);
        self.external.c.memory.set(this.doc(), docA);
    }

    fn StandardAuthData_init(&mut self, this: Ptr<StandardAuthData>, ownerPasswordA: Ptr<GString>, userPasswordA: Ptr<GString>) {
        self.external.c.memory.set(this.ownerPassword(), ownerPasswordA);
        self.external.c.memory.set(this.userPassword(), userPasswordA);
    }

    fn StandardAuthData_drop(&mut self, this: Ptr<StandardAuthData>) {
        if !self.external.c.memory.get(this.ownerPassword()).is_null() {
            self.GString_delete(self.external.c.memory.get(this.ownerPassword()));
        }
        if !self.external.c.memory.get(this.userPassword()).is_null() {
            self.GString_delete(self.external.c.memory.get(this.userPassword()));
        }
    }

    fn PDFCore_getPassword_virtual(&mut self, this: Ptr<PDFCore>) -> Ptr<GString> {
        unreachable!("C gives this no value")
    }
}
