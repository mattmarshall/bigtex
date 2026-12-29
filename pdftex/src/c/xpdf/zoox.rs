//! From `Zoox`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    pub(crate) fn ZxDoc_loadMem(&mut self, data: Ptr<i8>, dataLen: u32) -> Ptr<ZxDoc> {
        let mut doc: Ptr<ZxDoc> = Ptr::null();
        doc = self.ZxDoc_new();
        if self.ZxDoc_parse(doc, data, dataLen) == 0 {
            self.ZxDoc_delete(doc);
            return Ptr::null();
        }
        doc
    }

    pub(crate) fn ZxNode_findFirstChildElement(&mut self, this: Ptr<ZxNode>, type_: Ptr<i8>) -> Ptr<ZxElement> {
        let mut child: Ptr<ZxNode> = Ptr::null();
        child = self.external.c.memory.get(this.firstChild());
        while !child.is_null() {
            if self.ZxNode_isElement_2_virtual(child, type_) != 0 {
                return child.cast::<ZxElement>();
            }
            child = self.external.c.memory.get(child.next());
        }
        Ptr::null()
    }

    fn ZxDoc_new(&mut self) -> Ptr<ZxDoc> {
        let made: Ptr<ZxDoc> = self.external.c.memory.malloc(80).cast::<ZxDoc>();
        self.ZxDoc_init(made);
        made
    }

    fn ZxDoc_parse(&mut self, this: Ptr<ZxDoc>, data: Ptr<i8>, dataLen: u32) -> u8 {
        self.external.c.memory.set(this.parsePtr(), data);
        self.external.c.memory.set(this.parseEnd(), data.at(dataLen));
        self.ZxDoc_parseSpace(this);
        self.ZxDoc_parseXMLDecl(this, this.cast::<ZxNode>());
        self.ZxDoc_parseMisc(this, this.cast::<ZxNode>());
        self.ZxDoc_parseDocTypeDecl(this, this.cast::<ZxNode>());
        self.ZxDoc_parseMisc(this, this.cast::<ZxNode>());
        if self.ZxDoc_match(this, c!(b"<")) != 0 {
            self.ZxDoc_parseElement(this, this.cast::<ZxNode>());
        }
        self.ZxDoc_parseMisc(this, this.cast::<ZxNode>());
        i32::from(!self.external.c.memory.get(this.root()).is_null()) as u8
    }

    pub(crate) fn ZxDoc_drop(&mut self, this: Ptr<ZxDoc>) {
        self.external.c.memory.set(this.cast::<ZxNode>().class(), 101);
        self.ZxNode_drop(this.cast::<ZxNode>());
    }

    fn ZxDoc_init(&mut self, this: Ptr<ZxDoc>) {
        self.ZxNode_init(this.cast::<ZxNode>());
        self.external.c.memory.set(this.cast::<ZxNode>().class(), 101);
        self.external.c.memory.set(this.xmlDecl(), Ptr::null());
        self.external.c.memory.set(this.docTypeDecl(), Ptr::null());
        self.external.c.memory.set(this.root(), Ptr::null());
    }

    fn ZxDoc_parseSpace(&mut self, this: Ptr<ZxDoc>) {
        while self.external.c.memory.get(this.parsePtr()) < self.external.c.memory.get(this.parseEnd()) && (self.external.c.memory.get(self.external.c.memory.get(this.parsePtr())) as i32 == b' ' as i32 || self.external.c.memory.get(self.external.c.memory.get(this.parsePtr())) as i32 == b'\t' as i32 || self.external.c.memory.get(self.external.c.memory.get(this.parsePtr())) as i32 == b'\r' as i32 || self.external.c.memory.get(self.external.c.memory.get(this.parsePtr())) as i32 == b'\n' as i32) {
            self.external.c.memory.set(this.parsePtr(), self.external.c.memory.get(this.parsePtr()).at(1));
        }
    }

    fn ZxDoc_parseXMLDecl(&mut self, this: Ptr<ZxDoc>, par: Ptr<ZxNode>) {
        let mut version: Ptr<GString> = Ptr::null();
        let mut encoding: Ptr<GString> = Ptr::null();
        let mut s: Ptr<GString> = Ptr::null();
        let mut standalone: u8 = 0;
        if self.ZxDoc_match(this, c!(b"<?xml")) == 0 {
            return;
        }
        self.external.c.memory.set(this.parsePtr(), self.external.c.memory.get(this.parsePtr()).at(5));
        self.ZxDoc_parseSpace(this);
        version = Ptr::null();
        if self.ZxDoc_match(this, c!(b"version")) != 0 {
            self.external.c.memory.set(this.parsePtr(), self.external.c.memory.get(this.parsePtr()).at(7));
            self.ZxDoc_parseSpace(this);
            if self.ZxDoc_match(this, c!(b"=")) != 0 {
                self.external.c.memory.set(this.parsePtr(), self.external.c.memory.get(this.parsePtr()).at(1));
                self.ZxDoc_parseSpace(this);
                version = self.ZxDoc_parseQuotedString(this);
            }
        }
        if version.is_null() {
            version = self.GString_new_2(c!(b"1.0"));
        }
        self.ZxDoc_parseSpace(this);
        encoding = Ptr::null();
        if self.ZxDoc_match(this, c!(b"encoding")) != 0 {
            self.external.c.memory.set(this.parsePtr(), self.external.c.memory.get(this.parsePtr()).at(8));
            self.ZxDoc_parseSpace(this);
            if self.ZxDoc_match(this, c!(b"=")) != 0 {
                self.external.c.memory.set(this.parsePtr(), self.external.c.memory.get(this.parsePtr()).at(1));
                self.ZxDoc_parseSpace(this);
                encoding = self.ZxDoc_parseQuotedString(this);
            }
        }
        self.ZxDoc_parseSpace(this);
        standalone = 0;
        if self.ZxDoc_match(this, c!(b"standalone")) != 0 {
            self.external.c.memory.set(this.parsePtr(), self.external.c.memory.get(this.parsePtr()).at(10));
            self.ZxDoc_parseSpace(this);
            if self.ZxDoc_match(this, c!(b"=")) != 0 {
                self.external.c.memory.set(this.parsePtr(), self.external.c.memory.get(this.parsePtr()).at(1));
                self.ZxDoc_parseSpace(this);
                s = self.ZxDoc_parseQuotedString(this);
                standalone = i32::from(self.GString_cmp_2(s, c!(b"yes")) == 0) as u8;
                self.GString_delete(s);
            }
        }
        self.ZxDoc_parseSpace(this);
        if self.ZxDoc_match(this, c!(b"?>")) != 0 {
            self.external.c.memory.set(this.parsePtr(), self.external.c.memory.get(this.parsePtr()).at(2));
        }
        let value = self.ZxXMLDecl_new(version, encoding, standalone).cast::<ZxNode>();
        self.ZxNode_addChild_virtual(par, value);
    }

    fn ZxDoc_parseMisc(&mut self, this: Ptr<ZxDoc>, par: Ptr<ZxNode>) {
        while true {
            if self.ZxDoc_match(this, c!(b"<!--")) != 0 {
                self.ZxDoc_parseComment(this, par);
            } else if self.ZxDoc_match(this, c!(b"<?")) != 0 {
                self.ZxDoc_parsePI(this, par);
            } else if self.external.c.memory.get(this.parsePtr()) < self.external.c.memory.get(this.parseEnd()) && (self.external.c.memory.get(self.external.c.memory.get(this.parsePtr())) as i32 == b' ' as i32 || self.external.c.memory.get(self.external.c.memory.get(this.parsePtr())) as i32 == b'\t' as i32 || self.external.c.memory.get(self.external.c.memory.get(this.parsePtr())) as i32 == b'\r' as i32 || self.external.c.memory.get(self.external.c.memory.get(this.parsePtr())) as i32 == b'\n' as i32) {
                self.external.c.memory.set(this.parsePtr(), self.external.c.memory.get(this.parsePtr()).at(1));
            } else {
                break;
            }
        }
    }

    fn ZxDoc_parseDocTypeDecl(&mut self, this: Ptr<ZxDoc>, par: Ptr<ZxNode>) {
        let mut name: Ptr<GString> = Ptr::null();
        let mut state: i32 = 0;
        let mut c: i8 = 0;
        let mut quote: i8 = 0;
        if self.ZxDoc_match(this, c!(b"<!DOCTYPE")) == 0 {
            return;
        }
        self.external.c.memory.set(this.parsePtr(), self.external.c.memory.get(this.parsePtr()).at(9));
        self.ZxDoc_parseSpace(this);
        name = self.ZxDoc_parseName(this);
        self.ZxDoc_parseSpace(this);
        state = 0;
        quote = b'\0' as i8;
        while self.external.c.memory.get(this.parsePtr()) < self.external.c.memory.get(this.parseEnd()) && state < 4 {
            let old = self.external.c.memory.get(this.parsePtr());
            self.external.c.memory.set(this.parsePtr(), old.at(1));
            c = self.external.c.memory.get(old);
            match state {
                0 => {
                    if c as i32 == b'>' as i32 {
                        state = 4;
                    } else if c as i32 == b'"' as i32 || c as i32 == b'\'' as i32 {
                        state = 1;
                    } else if c as i32 == b'[' as i32 {
                        state = 2;
                    }
                }
                1 => {
                    if c as i32 == quote as i32 {
                        state = 0;
                    }
                }
                2 => {
                    if c as i32 == b']' as i32 {
                        state = 0;
                    } else if c as i32 == b'"' as i32 || c as i32 == b'\'' as i32 {
                        state = 3;
                    }
                }
                3 => {
                    if c as i32 == quote as i32 {
                        state = 2;
                    }
                }
                _ => {}
            }
        }
        let value = self.ZxDocTypeDecl_new(name).cast::<ZxNode>();
        self.ZxNode_addChild_virtual(par, value);
    }

    fn ZxDoc_match(&mut self, this: Ptr<ZxDoc>, s: Ptr<i8>) -> u8 {
        let mut n: i32 = 0;
        n = self.external.c.memory.strlen(s) as i32;
        i32::from(self.external.c.memory.get(this.parseEnd()).since(self.external.c.memory.get(this.parsePtr())) >= n as i64 && self.external.c.memory.strncmp(self.external.c.memory.get(this.parsePtr()), s, n as u64) == 0) as u8
    }

    fn ZxDoc_parseElement(&mut self, this: Ptr<ZxDoc>, par: Ptr<ZxNode>) {
        let mut type_: Ptr<GString> = Ptr::null();
        let mut elem: Ptr<ZxElement> = Ptr::null();
        let mut attr: Ptr<ZxAttr> = Ptr::null();
        self.external.c.memory.set(this.parsePtr(), self.external.c.memory.get(this.parsePtr()).at(1));
        type_ = self.ZxDoc_parseName(this);
        elem = self.ZxElement_new(type_);
        self.ZxDoc_parseSpace(this);
        while {
            attr = self.ZxDoc_parseAttr(this);
            !attr.is_null()
        } {
            self.ZxElement_addAttr(elem, attr);
            self.ZxDoc_parseSpace(this);
        }
        if self.ZxDoc_match(this, c!(b"/>")) != 0 {
            self.external.c.memory.set(this.parsePtr(), self.external.c.memory.get(this.parsePtr()).at(2));
        } else if self.ZxDoc_match(this, c!(b">")) != 0 {
            self.external.c.memory.set(this.parsePtr(), self.external.c.memory.get(this.parsePtr()).at(1));
            self.ZxDoc_parseContent(this, elem);
        }
        self.ZxNode_addChild_virtual(par, elem.cast::<ZxNode>());
    }

    pub(crate) fn ZxElement_findAttr(&mut self, this: Ptr<ZxElement>, attrName: Ptr<i8>) -> Ptr<ZxAttr> {
        self.GHash_lookup_2(self.external.c.memory.get(this.attrs()), attrName).cast::<ZxAttr>()
    }

    pub(crate) fn ZxNode_drop(&mut self, this: Ptr<ZxNode>) {
        self.external.c.memory.set(this.class(), 100);
        let mut child: Ptr<ZxNode> = Ptr::null();
        while !self.external.c.memory.get(this.firstChild()).is_null() {
            child = self.external.c.memory.get(this.firstChild());
            self.external.c.memory.set(this.firstChild(), self.external.c.memory.get(self.external.c.memory.get(this.firstChild()).next()));
            self.ZxNode_delete(child);
        }
    }

    fn ZxNode_init(&mut self, this: Ptr<ZxNode>) {
        self.external.c.memory.set(this.class(), 100);
        self.external.c.memory.set(this.next(), Ptr::null());
        self.external.c.memory.set(this.parent(), Ptr::null());
        let value = Ptr::null();
        self.external.c.memory.set(this.lastChild(), value);
        self.external.c.memory.set(this.firstChild(), value);
    }

    fn ZxDoc_parseQuotedString(&mut self, this: Ptr<ZxDoc>) -> Ptr<GString> {
        let mut s: Ptr<GString> = Ptr::null();
        let mut start: Ptr<i8> = Ptr::null();
        let mut quote: i8 = 0;
        if self.external.c.memory.get(this.parsePtr()) < self.external.c.memory.get(this.parseEnd()) && (self.external.c.memory.get(self.external.c.memory.get(this.parsePtr())) as i32 == b'"' as i32 || self.external.c.memory.get(self.external.c.memory.get(this.parsePtr())) as i32 == b'\'' as i32) {
            let old = self.external.c.memory.get(this.parsePtr());
            self.external.c.memory.set(this.parsePtr(), old.at(1));
            quote = self.external.c.memory.get(old);
            start = self.external.c.memory.get(this.parsePtr());
            while self.external.c.memory.get(this.parsePtr()) < self.external.c.memory.get(this.parseEnd()) && self.external.c.memory.get(self.external.c.memory.get(this.parsePtr())) as i32 != quote as i32 {
                self.external.c.memory.set(this.parsePtr(), self.external.c.memory.get(this.parsePtr()).at(1));
            }
            s = self.GString_new_3(start, self.external.c.memory.get(this.parsePtr()).since(start) as i32);
            if self.external.c.memory.get(this.parsePtr()) < self.external.c.memory.get(this.parseEnd()) && self.external.c.memory.get(self.external.c.memory.get(this.parsePtr())) as i32 == quote as i32 {
                self.external.c.memory.set(this.parsePtr(), self.external.c.memory.get(this.parsePtr()).at(1));
            }
        } else {
            s = self.GString_new();
        }
        s
    }

    pub(crate) fn ZxDoc_addChild(&mut self, this: Ptr<ZxDoc>, node: Ptr<ZxNode>) {
        if self.ZxNode_isXMLDecl_virtual(node) != 0 && self.external.c.memory.get(this.xmlDecl()).is_null() {
            self.external.c.memory.set(this.xmlDecl(), node.cast::<ZxXMLDecl>());
        } else if self.ZxNode_isDocTypeDecl_virtual(node) != 0 && self.external.c.memory.get(this.docTypeDecl()).is_null() {
            self.external.c.memory.set(this.docTypeDecl(), node.cast::<ZxDocTypeDecl>());
        } else if self.ZxNode_isElement_virtual(node) != 0 && self.external.c.memory.get(this.root()).is_null() {
            self.external.c.memory.set(this.root(), node.cast::<ZxElement>());
        }
        self.ZxNode_addChild(this.cast::<ZxNode>(), node);
    }

    pub(crate) fn ZxNode_addChild(&mut self, this: Ptr<ZxNode>, child: Ptr<ZxNode>) {
        if !self.external.c.memory.get(this.lastChild()).is_null() {
            self.external.c.memory.set(self.external.c.memory.get(this.lastChild()).next(), child);
            self.external.c.memory.set(this.lastChild(), child);
        } else {
            let value = child;
            self.external.c.memory.set(this.lastChild(), value);
            self.external.c.memory.set(this.firstChild(), value);
        }
        self.external.c.memory.set(child.parent(), this);
        self.external.c.memory.set(child.next(), Ptr::null());
    }

    pub(crate) fn ZxXMLDecl_drop(&mut self, this: Ptr<ZxXMLDecl>) {
        self.external.c.memory.set(this.cast::<ZxNode>().class(), 99);
        self.GString_delete(self.external.c.memory.get(this.version()));
        if !self.external.c.memory.get(this.encoding()).is_null() {
            self.GString_delete(self.external.c.memory.get(this.encoding()));
        }
        self.ZxNode_drop(this.cast::<ZxNode>());
    }

    fn ZxXMLDecl_new(&mut self, versionA: Ptr<GString>, encodingA: Ptr<GString>, standaloneA: u8) -> Ptr<ZxXMLDecl> {
        let made: Ptr<ZxXMLDecl> = self.external.c.memory.malloc(64).cast::<ZxXMLDecl>();
        self.ZxXMLDecl_init(made, versionA, encodingA, standaloneA);
        made
    }

    fn ZxDoc_parseComment(&mut self, this: Ptr<ZxDoc>, par: Ptr<ZxNode>) {
        let mut start: Ptr<i8> = Ptr::null();
        self.external.c.memory.set(this.parsePtr(), self.external.c.memory.get(this.parsePtr()).at(4));
        start = self.external.c.memory.get(this.parsePtr());
        while self.external.c.memory.get(this.parsePtr()) <= self.external.c.memory.get(this.parseEnd()).at(-3) {
            if self.external.c.memory.strncmp(self.external.c.memory.get(this.parsePtr()), c!(b"-->"), 3) == 0 {
                let value = self.GString_new_3(start, self.external.c.memory.get(this.parsePtr()).since(start) as i32);
                let value_2 = self.ZxComment_new(value).cast::<ZxNode>();
                self.ZxNode_addChild_virtual(par, value_2);
                self.external.c.memory.set(this.parsePtr(), self.external.c.memory.get(this.parsePtr()).at(3));
                return;
            }
            self.external.c.memory.set(this.parsePtr(), self.external.c.memory.get(this.parsePtr()).at(1));
        }
        self.external.c.memory.set(this.parsePtr(), self.external.c.memory.get(this.parseEnd()));
    }

    fn ZxDoc_parsePI(&mut self, this: Ptr<ZxDoc>, par: Ptr<ZxNode>) {
        let mut target: Ptr<GString> = Ptr::null();
        let mut start: Ptr<i8> = Ptr::null();
        self.external.c.memory.set(this.parsePtr(), self.external.c.memory.get(this.parsePtr()).at(2));
        target = self.ZxDoc_parseName(this);
        self.ZxDoc_parseSpace(this);
        start = self.external.c.memory.get(this.parsePtr());
        while self.external.c.memory.get(this.parsePtr()) <= self.external.c.memory.get(this.parseEnd()).at(-2) {
            if self.external.c.memory.strncmp(self.external.c.memory.get(this.parsePtr()), c!(b"?>"), 2) == 0 {
                let value = self.GString_new_3(start, self.external.c.memory.get(this.parsePtr()).since(start) as i32);
                let value_2 = self.ZxPI_new(target, value).cast::<ZxNode>();
                self.ZxNode_addChild_virtual(par, value_2);
                self.external.c.memory.set(this.parsePtr(), self.external.c.memory.get(this.parsePtr()).at(2));
                return;
            }
            self.external.c.memory.set(this.parsePtr(), self.external.c.memory.get(this.parsePtr()).at(1));
        }
        self.external.c.memory.set(this.parsePtr(), self.external.c.memory.get(this.parseEnd()));
        let value_3 = self.GString_new_3(start, self.external.c.memory.get(this.parsePtr()).since(start) as i32);
        let value_4 = self.ZxPI_new(target, value_3).cast::<ZxNode>();
        self.ZxNode_addChild_virtual(par, value_4);
    }

    fn ZxDoc_parseName(&mut self, this: Ptr<ZxDoc>) -> Ptr<GString> {
        let mut name: Ptr<GString> = Ptr::null();
        name = self.GString_new();
        if self.external.c.memory.get(this.parsePtr()) < self.external.c.memory.get(this.parseEnd()) && self.external.c.memory.get(self.external.c.nameStartChar.at(self.external.c.memory.get(self.external.c.memory.get(this.parsePtr())) as i32 & 255)) != 0 {
            let old = self.external.c.memory.get(this.parsePtr());
            self.external.c.memory.set(this.parsePtr(), old.at(1));
            self.GString_append(name, self.external.c.memory.get(old));
            while self.external.c.memory.get(this.parsePtr()) < self.external.c.memory.get(this.parseEnd()) && self.external.c.memory.get(self.external.c.nameChar.at(self.external.c.memory.get(self.external.c.memory.get(this.parsePtr())) as i32 & 255)) != 0 {
                let old_2 = self.external.c.memory.get(this.parsePtr());
                self.external.c.memory.set(this.parsePtr(), old_2.at(1));
                self.GString_append(name, self.external.c.memory.get(old_2));
            }
        }
        name
    }

    pub(crate) fn ZxDocTypeDecl_drop(&mut self, this: Ptr<ZxDocTypeDecl>) {
        self.external.c.memory.set(this.cast::<ZxNode>().class(), 98);
        self.GString_delete(self.external.c.memory.get(this.name()));
        self.ZxNode_drop(this.cast::<ZxNode>());
    }

    fn ZxDocTypeDecl_new(&mut self, nameA: Ptr<GString>) -> Ptr<ZxDocTypeDecl> {
        let made: Ptr<ZxDocTypeDecl> = self.external.c.memory.malloc(48).cast::<ZxDocTypeDecl>();
        self.ZxDocTypeDecl_init(made, nameA);
        made
    }

    pub(crate) fn ZxElement_isElement_2(&mut self, this: Ptr<ZxElement>, typeA: Ptr<i8>) -> u8 {
        i32::from(self.GString_cmp_2(self.external.c.memory.get(this.type_()), typeA) == 0) as u8
    }

    pub(crate) fn ZxElement_drop(&mut self, this: Ptr<ZxElement>) {
        let frame = self.external.c.memory.enter();
        let _iter = self.external.c.memory.local::<Ptr<GHashIter>>(1);
        let _key = self.external.c.memory.local::<Ptr<GString>>(1);
        let _p = self.external.c.memory.local::<Ptr<Void>>(1);
        self.external.c.memory.set(this.cast::<ZxNode>().class(), 72);
        self.GString_delete(self.external.c.memory.get(this.type_()));
        loop {
            let _hash: Ptr<GHash> = self.external.c.memory.get(this.attrs());
            {
                self.GHash_startIter(_hash, _iter);
                while self.GHash_getNext(_hash, _iter, _key, _p) != 0 {
                    self.ZxAttr_delete(self.external.c.memory.get(_p).cast::<ZxAttr>());
                }
                self.GHash_delete(_hash);
            }
            if !false {
                break;
            }
        }
        self.ZxNode_drop(this.cast::<ZxNode>());
        self.external.c.memory.leave(frame);
    }

    fn ZxElement_new(&mut self, typeA: Ptr<GString>) -> Ptr<ZxElement> {
        let made: Ptr<ZxElement> = self.external.c.memory.malloc(72).cast::<ZxElement>();
        self.ZxElement_init(made, typeA);
        made
    }

    fn ZxDoc_parseAttr(&mut self, this: Ptr<ZxDoc>) -> Ptr<ZxAttr> {
        let mut name: Ptr<GString> = Ptr::null();
        let mut value: Ptr<GString> = Ptr::null();
        let mut start: Ptr<i8> = Ptr::null();
        let mut quote: i8 = 0;
        let mut c: i8 = 0;
        let mut x: u32 = 0;
        let mut n: i32 = 0;
        name = self.ZxDoc_parseName(this);
        self.ZxDoc_parseSpace(this);
        if self.ZxDoc_match(this, c!(b"=")) == 0 {
            self.GString_delete(name);
            return Ptr::null();
        }
        self.external.c.memory.set(this.parsePtr(), self.external.c.memory.get(this.parsePtr()).at(1));
        self.ZxDoc_parseSpace(this);
        if !(self.external.c.memory.get(this.parsePtr()) < self.external.c.memory.get(this.parseEnd()) && (self.external.c.memory.get(self.external.c.memory.get(this.parsePtr())) as i32 == b'"' as i32 || self.external.c.memory.get(self.external.c.memory.get(this.parsePtr())) as i32 == b'\'' as i32)) {
            self.GString_delete(name);
            return Ptr::null();
        }
        let old = self.external.c.memory.get(this.parsePtr());
        self.external.c.memory.set(this.parsePtr(), old.at(1));
        quote = self.external.c.memory.get(old);
        value = self.GString_new();
        while self.external.c.memory.get(this.parsePtr()) < self.external.c.memory.get(this.parseEnd()) && self.external.c.memory.get(self.external.c.memory.get(this.parsePtr())) as i32 != quote as i32 {
            if self.external.c.memory.get(self.external.c.memory.get(this.parsePtr())) as i32 == b'&' as i32 {
                self.external.c.memory.set(this.parsePtr(), self.external.c.memory.get(this.parsePtr()).at(1));
                if self.external.c.memory.get(this.parsePtr()) < self.external.c.memory.get(this.parseEnd()) && self.external.c.memory.get(self.external.c.memory.get(this.parsePtr())) as i32 == b'#' as i32 {
                    self.external.c.memory.set(this.parsePtr(), self.external.c.memory.get(this.parsePtr()).at(1));
                    if self.external.c.memory.get(this.parsePtr()) < self.external.c.memory.get(this.parseEnd()) && self.external.c.memory.get(self.external.c.memory.get(this.parsePtr())) as i32 == b'x' as i32 {
                        self.external.c.memory.set(this.parsePtr(), self.external.c.memory.get(this.parsePtr()).at(1));
                        x = 0;
                        while self.external.c.memory.get(this.parsePtr()) < self.external.c.memory.get(this.parseEnd()) {
                            c = self.external.c.memory.get(self.external.c.memory.get(this.parsePtr()));
                            if c as i32 >= b'0' as i32 && (c as i32) <= b'9' as i32 {
                                x = (x << 4).wrapping_add((c as i32 - b'0' as i32) as u32);
                            } else if c as i32 >= b'a' as i32 && (c as i32) <= b'f' as i32 {
                                x = (x << 4).wrapping_add((10 + c as i32 - b'a' as i32) as u32);
                            } else if c as i32 >= b'A' as i32 && (c as i32) <= b'F' as i32 {
                                x = (x << 4).wrapping_add((10 + c as i32 - b'A' as i32) as u32);
                            } else {
                                break;
                            }
                            self.external.c.memory.set(this.parsePtr(), self.external.c.memory.get(this.parsePtr()).at(1));
                        }
                        if self.external.c.memory.get(this.parsePtr()) < self.external.c.memory.get(this.parseEnd()) && self.external.c.memory.get(self.external.c.memory.get(this.parsePtr())) as i32 == b';' as i32 {
                            self.external.c.memory.set(this.parsePtr(), self.external.c.memory.get(this.parsePtr()).at(1));
                        }
                        self.ZxDoc_appendUTF8(this, value, x);
                    } else {
                        x = 0;
                        while self.external.c.memory.get(this.parsePtr()) < self.external.c.memory.get(this.parseEnd()) {
                            c = self.external.c.memory.get(self.external.c.memory.get(this.parsePtr()));
                            if c as i32 >= b'0' as i32 && (c as i32) <= b'9' as i32 {
                                x = x.wrapping_mul(10).wrapping_add((c as i32 - b'0' as i32) as u32);
                            } else {
                                break;
                            }
                            self.external.c.memory.set(this.parsePtr(), self.external.c.memory.get(this.parsePtr()).at(1));
                        }
                        if self.external.c.memory.get(this.parsePtr()) < self.external.c.memory.get(this.parseEnd()) && self.external.c.memory.get(self.external.c.memory.get(this.parsePtr())) as i32 == b';' as i32 {
                            self.external.c.memory.set(this.parsePtr(), self.external.c.memory.get(this.parsePtr()).at(1));
                        }
                        self.ZxDoc_appendUTF8(this, value, x);
                    }
                } else {
                    start = self.external.c.memory.get(this.parsePtr());
                    self.external.c.memory.set(this.parsePtr(), self.external.c.memory.get(this.parsePtr()).at(1));
                    while self.external.c.memory.get(this.parsePtr()) < self.external.c.memory.get(this.parseEnd()) && self.external.c.memory.get(self.external.c.memory.get(this.parsePtr())) as i32 != b';' as i32 && self.external.c.memory.get(self.external.c.memory.get(this.parsePtr())) as i32 != quote as i32 && self.external.c.memory.get(self.external.c.memory.get(this.parsePtr())) as i32 != b'&' as i32 {
                        self.external.c.memory.set(this.parsePtr(), self.external.c.memory.get(this.parsePtr()).at(1));
                    }
                    n = self.external.c.memory.get(this.parsePtr()).since(start) as i32;
                    if self.external.c.memory.get(this.parsePtr()) < self.external.c.memory.get(this.parseEnd()) && self.external.c.memory.get(self.external.c.memory.get(this.parsePtr())) as i32 == b';' as i32 {
                        self.external.c.memory.set(this.parsePtr(), self.external.c.memory.get(this.parsePtr()).at(1));
                    }
                    if n == 2 && self.external.c.memory.strncmp(start, c!(b"lt"), 2) == 0 {
                        self.GString_append(value, b'<' as i8);
                    } else if n == 2 && self.external.c.memory.strncmp(start, c!(b"gt"), 2) == 0 {
                        self.GString_append(value, b'>' as i8);
                    } else if n == 3 && self.external.c.memory.strncmp(start, c!(b"amp"), 3) == 0 {
                        self.GString_append(value, b'&' as i8);
                    } else if n == 4 && self.external.c.memory.strncmp(start, c!(b"apos"), 4) == 0 {
                        self.GString_append(value, b'\'' as i8);
                    } else if n == 4 && self.external.c.memory.strncmp(start, c!(b"quot"), 4) == 0 {
                        self.GString_append(value, b'"' as i8);
                    } else {
                        self.GString_append_4(value, start.at(-1), self.external.c.memory.get(this.parsePtr()).since(start) as i32 + 1);
                    }
                }
            } else {
                start = self.external.c.memory.get(this.parsePtr());
                self.external.c.memory.set(this.parsePtr(), self.external.c.memory.get(this.parsePtr()).at(1));
                while self.external.c.memory.get(this.parsePtr()) < self.external.c.memory.get(this.parseEnd()) && self.external.c.memory.get(self.external.c.memory.get(this.parsePtr())) as i32 != quote as i32 && self.external.c.memory.get(self.external.c.memory.get(this.parsePtr())) as i32 != b'&' as i32 {
                    self.external.c.memory.set(this.parsePtr(), self.external.c.memory.get(this.parsePtr()).at(1));
                }
                self.GString_append_4(value, start, self.external.c.memory.get(this.parsePtr()).since(start) as i32);
            }
        }
        if self.external.c.memory.get(this.parsePtr()) < self.external.c.memory.get(this.parseEnd()) && self.external.c.memory.get(self.external.c.memory.get(this.parsePtr())) as i32 == quote as i32 {
            self.external.c.memory.set(this.parsePtr(), self.external.c.memory.get(this.parsePtr()).at(1));
        }
        self.ZxAttr_new(name, value)
    }

    fn ZxElement_addAttr(&mut self, this: Ptr<ZxElement>, attr: Ptr<ZxAttr>) {
        let value = self.ZxAttr_getName(attr);
        self.GHash_add(self.external.c.memory.get(this.attrs()), value, attr.cast::<Void>());
        if !self.external.c.memory.get(this.lastAttr()).is_null() {
            self.external.c.memory.set(self.external.c.memory.get(this.lastAttr()).next(), attr);
            self.external.c.memory.set(this.lastAttr(), attr);
        } else {
            let value_2 = attr;
            self.external.c.memory.set(this.lastAttr(), value_2);
            self.external.c.memory.set(this.firstAttr(), value_2);
        }
        self.external.c.memory.set(attr.parent(), this);
        self.external.c.memory.set(attr.next(), Ptr::null());
    }

    fn ZxDoc_parseContent(&mut self, this: Ptr<ZxDoc>, par: Ptr<ZxElement>) {
        let mut endType: Ptr<GString> = Ptr::null();
        let value = self.GString_new_2(c!(b"</"));
        let value_2 = self.ZxElement_getType(par);
        endType = self.GString_append_2(value, value_2);
        while self.external.c.memory.get(this.parsePtr()) < self.external.c.memory.get(this.parseEnd()) {
            let value_3 = self.GString_getCString(endType);
            if self.ZxDoc_match(this, value_3) != 0 {
                let value_4 = self.GString_getLength(endType);
                self.external.c.memory.set(this.parsePtr(), self.external.c.memory.get(this.parsePtr()).at(value_4));
                self.ZxDoc_parseSpace(this);
                if self.ZxDoc_match(this, c!(b">")) != 0 {
                    self.external.c.memory.set(this.parsePtr(), self.external.c.memory.get(this.parsePtr()).at(1));
                }
                break;
            } else if self.ZxDoc_match(this, c!(b"<?")) != 0 {
                self.ZxDoc_parsePI(this, par.cast::<ZxNode>());
            } else if self.ZxDoc_match(this, c!(b"<![CDATA[")) != 0 {
                self.ZxDoc_parseCDSect(this, par.cast::<ZxNode>());
            } else if self.ZxDoc_match(this, c!(b"<!--")) != 0 {
                self.ZxDoc_parseComment(this, par.cast::<ZxNode>());
            } else if self.ZxDoc_match(this, c!(b"<")) != 0 {
                self.ZxDoc_parseElement(this, par.cast::<ZxNode>());
            } else {
                self.ZxDoc_parseCharData(this, par);
            }
        }
        self.GString_delete(endType);
    }

    fn ZxXMLDecl_init(&mut self, this: Ptr<ZxXMLDecl>, versionA: Ptr<GString>, encodingA: Ptr<GString>, standaloneA: u8) {
        self.ZxNode_init(this.cast::<ZxNode>());
        self.external.c.memory.set(this.cast::<ZxNode>().class(), 99);
        self.external.c.memory.set(this.version(), versionA);
        self.external.c.memory.set(this.encoding(), encodingA);
        self.external.c.memory.set(this.standalone(), standaloneA);
    }

    pub(crate) fn ZxComment_drop(&mut self, this: Ptr<ZxComment>) {
        self.external.c.memory.set(this.cast::<ZxNode>().class(), 102);
        self.GString_delete(self.external.c.memory.get(this.text()));
        self.ZxNode_drop(this.cast::<ZxNode>());
    }

    fn ZxComment_new(&mut self, textA: Ptr<GString>) -> Ptr<ZxComment> {
        let made: Ptr<ZxComment> = self.external.c.memory.malloc(48).cast::<ZxComment>();
        self.ZxComment_init(made, textA);
        made
    }

    pub(crate) fn ZxPI_drop(&mut self, this: Ptr<ZxPI>) {
        self.external.c.memory.set(this.cast::<ZxNode>().class(), 103);
        self.GString_delete(self.external.c.memory.get(this.target()));
        self.GString_delete(self.external.c.memory.get(this.text()));
        self.ZxNode_drop(this.cast::<ZxNode>());
    }

    fn ZxPI_new(&mut self, targetA: Ptr<GString>, textA: Ptr<GString>) -> Ptr<ZxPI> {
        let made: Ptr<ZxPI> = self.external.c.memory.malloc(56).cast::<ZxPI>();
        self.ZxPI_init(made, targetA, textA);
        made
    }

    fn ZxDocTypeDecl_init(&mut self, this: Ptr<ZxDocTypeDecl>, nameA: Ptr<GString>) {
        self.ZxNode_init(this.cast::<ZxNode>());
        self.external.c.memory.set(this.cast::<ZxNode>().class(), 98);
        self.external.c.memory.set(this.name(), nameA);
    }

    fn ZxElement_init(&mut self, this: Ptr<ZxElement>, typeA: Ptr<GString>) {
        self.ZxNode_init(this.cast::<ZxNode>());
        self.external.c.memory.set(this.cast::<ZxNode>().class(), 72);
        self.external.c.memory.set(this.type_(), typeA);
        let value = self.GHash_new(0);
        self.external.c.memory.set(this.attrs(), value);
        let value_2 = Ptr::null();
        self.external.c.memory.set(this.lastAttr(), value_2);
        self.external.c.memory.set(this.firstAttr(), value_2);
    }

    fn ZxDoc_appendUTF8(&mut self, this: Ptr<ZxDoc>, s: Ptr<GString>, c: u32) {
        if c <= 127 {
            self.GString_append(s, c as i8);
        } else if c <= 2047 {
            self.GString_append(s, 192_u32.wrapping_add(c >> 6) as i8);
            self.GString_append(s, 128_u32.wrapping_add(c & 63) as i8);
        } else if c <= 65535 {
            self.GString_append(s, 224_u32.wrapping_add(c >> 12) as i8);
            self.GString_append(s, 128_u32.wrapping_add(c >> 6 & 63) as i8);
            self.GString_append(s, 128_u32.wrapping_add(c & 63) as i8);
        } else if c <= 2097151 {
            self.GString_append(s, 240_u32.wrapping_add(c >> 18) as i8);
            self.GString_append(s, 128_u32.wrapping_add(c >> 12 & 63) as i8);
            self.GString_append(s, 128_u32.wrapping_add(c >> 6 & 63) as i8);
            self.GString_append(s, 128_u32.wrapping_add(c & 63) as i8);
        } else if c <= 67108863 {
            self.GString_append(s, 248_u32.wrapping_add(c >> 24) as i8);
            self.GString_append(s, 128_u32.wrapping_add(c >> 18 & 63) as i8);
            self.GString_append(s, 128_u32.wrapping_add(c >> 12 & 63) as i8);
            self.GString_append(s, 128_u32.wrapping_add(c >> 6 & 63) as i8);
            self.GString_append(s, 128_u32.wrapping_add(c & 63) as i8);
        } else if c <= 2147483647 {
            self.GString_append(s, 252_u32.wrapping_add(c >> 30) as i8);
            self.GString_append(s, 128_u32.wrapping_add(c >> 24 & 63) as i8);
            self.GString_append(s, 128_u32.wrapping_add(c >> 18 & 63) as i8);
            self.GString_append(s, 128_u32.wrapping_add(c >> 12 & 63) as i8);
            self.GString_append(s, 128_u32.wrapping_add(c >> 6 & 63) as i8);
            self.GString_append(s, 128_u32.wrapping_add(c & 63) as i8);
        }
    }

    fn ZxAttr_new(&mut self, nameA: Ptr<GString>, valueA: Ptr<GString>) -> Ptr<ZxAttr> {
        let made: Ptr<ZxAttr> = self.external.c.memory.malloc(32).cast::<ZxAttr>();
        self.ZxAttr_init(made, nameA, valueA);
        made
    }

    fn ZxDoc_parseCDSect(&mut self, this: Ptr<ZxDoc>, par: Ptr<ZxNode>) {
        let mut start: Ptr<i8> = Ptr::null();
        self.external.c.memory.set(this.parsePtr(), self.external.c.memory.get(this.parsePtr()).at(9));
        start = self.external.c.memory.get(this.parsePtr());
        while self.external.c.memory.get(this.parsePtr()) < self.external.c.memory.get(this.parseEnd()).at(-3) {
            if self.external.c.memory.strncmp(self.external.c.memory.get(this.parsePtr()), c!(b"]]>"), 3) == 0 {
                let value = self.GString_new_3(start, self.external.c.memory.get(this.parsePtr()).since(start) as i32);
                let value_2 = self.ZxCharData_new(value, 0).cast::<ZxNode>();
                self.ZxNode_addChild_virtual(par, value_2);
                self.external.c.memory.set(this.parsePtr(), self.external.c.memory.get(this.parsePtr()).at(3));
                return;
            }
            self.external.c.memory.set(this.parsePtr(), self.external.c.memory.get(this.parsePtr()).at(1));
        }
        self.external.c.memory.set(this.parsePtr(), self.external.c.memory.get(this.parseEnd()));
        let value_3 = self.GString_new_3(start, self.external.c.memory.get(this.parsePtr()).since(start) as i32);
        let value_4 = self.ZxCharData_new(value_3, 0).cast::<ZxNode>();
        self.ZxNode_addChild_virtual(par, value_4);
    }

    fn ZxDoc_parseCharData(&mut self, this: Ptr<ZxDoc>, par: Ptr<ZxElement>) {
        let mut data: Ptr<GString> = Ptr::null();
        let mut start: Ptr<i8> = Ptr::null();
        let mut c: i8 = 0;
        let mut x: u32 = 0;
        let mut n: i32 = 0;
        data = self.GString_new();
        while self.external.c.memory.get(this.parsePtr()) < self.external.c.memory.get(this.parseEnd()) && self.external.c.memory.get(self.external.c.memory.get(this.parsePtr())) as i32 != b'<' as i32 {
            if self.external.c.memory.get(self.external.c.memory.get(this.parsePtr())) as i32 == b'&' as i32 {
                self.external.c.memory.set(this.parsePtr(), self.external.c.memory.get(this.parsePtr()).at(1));
                if self.external.c.memory.get(this.parsePtr()) < self.external.c.memory.get(this.parseEnd()) && self.external.c.memory.get(self.external.c.memory.get(this.parsePtr())) as i32 == b'#' as i32 {
                    self.external.c.memory.set(this.parsePtr(), self.external.c.memory.get(this.parsePtr()).at(1));
                    if self.external.c.memory.get(this.parsePtr()) < self.external.c.memory.get(this.parseEnd()) && self.external.c.memory.get(self.external.c.memory.get(this.parsePtr())) as i32 == b'x' as i32 {
                        self.external.c.memory.set(this.parsePtr(), self.external.c.memory.get(this.parsePtr()).at(1));
                        x = 0;
                        while self.external.c.memory.get(this.parsePtr()) < self.external.c.memory.get(this.parseEnd()) {
                            c = self.external.c.memory.get(self.external.c.memory.get(this.parsePtr()));
                            if c as i32 >= b'0' as i32 && (c as i32) <= b'9' as i32 {
                                x = (x << 4).wrapping_add((c as i32 - b'0' as i32) as u32);
                            } else if c as i32 >= b'a' as i32 && (c as i32) <= b'f' as i32 {
                                x = (x << 4).wrapping_add((10 + c as i32 - b'a' as i32) as u32);
                            } else if c as i32 >= b'A' as i32 && (c as i32) <= b'F' as i32 {
                                x = (x << 4).wrapping_add((10 + c as i32 - b'A' as i32) as u32);
                            } else {
                                break;
                            }
                            self.external.c.memory.set(this.parsePtr(), self.external.c.memory.get(this.parsePtr()).at(1));
                        }
                        if self.external.c.memory.get(this.parsePtr()) < self.external.c.memory.get(this.parseEnd()) && self.external.c.memory.get(self.external.c.memory.get(this.parsePtr())) as i32 == b';' as i32 {
                            self.external.c.memory.set(this.parsePtr(), self.external.c.memory.get(this.parsePtr()).at(1));
                        }
                        self.ZxDoc_appendUTF8(this, data, x);
                    } else {
                        x = 0;
                        while self.external.c.memory.get(this.parsePtr()) < self.external.c.memory.get(this.parseEnd()) {
                            c = self.external.c.memory.get(self.external.c.memory.get(this.parsePtr()));
                            if c as i32 >= b'0' as i32 && (c as i32) <= b'9' as i32 {
                                x = x.wrapping_mul(10).wrapping_add((c as i32 - b'0' as i32) as u32);
                            } else {
                                break;
                            }
                            self.external.c.memory.set(this.parsePtr(), self.external.c.memory.get(this.parsePtr()).at(1));
                        }
                        if self.external.c.memory.get(this.parsePtr()) < self.external.c.memory.get(this.parseEnd()) && self.external.c.memory.get(self.external.c.memory.get(this.parsePtr())) as i32 == b';' as i32 {
                            self.external.c.memory.set(this.parsePtr(), self.external.c.memory.get(this.parsePtr()).at(1));
                        }
                        self.ZxDoc_appendUTF8(this, data, x);
                    }
                } else {
                    start = self.external.c.memory.get(this.parsePtr());
                    self.external.c.memory.set(this.parsePtr(), self.external.c.memory.get(this.parsePtr()).at(1));
                    while self.external.c.memory.get(this.parsePtr()) < self.external.c.memory.get(this.parseEnd()) && self.external.c.memory.get(self.external.c.memory.get(this.parsePtr())) as i32 != b';' as i32 && self.external.c.memory.get(self.external.c.memory.get(this.parsePtr())) as i32 != b'<' as i32 && self.external.c.memory.get(self.external.c.memory.get(this.parsePtr())) as i32 != b'&' as i32 {
                        self.external.c.memory.set(this.parsePtr(), self.external.c.memory.get(this.parsePtr()).at(1));
                    }
                    n = self.external.c.memory.get(this.parsePtr()).since(start) as i32;
                    if self.external.c.memory.get(this.parsePtr()) < self.external.c.memory.get(this.parseEnd()) && self.external.c.memory.get(self.external.c.memory.get(this.parsePtr())) as i32 == b';' as i32 {
                        self.external.c.memory.set(this.parsePtr(), self.external.c.memory.get(this.parsePtr()).at(1));
                    }
                    if n == 2 && self.external.c.memory.strncmp(start, c!(b"lt"), 2) == 0 {
                        self.GString_append(data, b'<' as i8);
                    } else if n == 2 && self.external.c.memory.strncmp(start, c!(b"gt"), 2) == 0 {
                        self.GString_append(data, b'>' as i8);
                    } else if n == 3 && self.external.c.memory.strncmp(start, c!(b"amp"), 3) == 0 {
                        self.GString_append(data, b'&' as i8);
                    } else if n == 4 && self.external.c.memory.strncmp(start, c!(b"apos"), 4) == 0 {
                        self.GString_append(data, b'\'' as i8);
                    } else if n == 4 && self.external.c.memory.strncmp(start, c!(b"quot"), 4) == 0 {
                        self.GString_append(data, b'"' as i8);
                    } else {
                        self.GString_append_4(data, start.at(-1), self.external.c.memory.get(this.parsePtr()).since(start) as i32 + 1);
                    }
                }
            } else {
                start = self.external.c.memory.get(this.parsePtr());
                self.external.c.memory.set(this.parsePtr(), self.external.c.memory.get(this.parsePtr()).at(1));
                while self.external.c.memory.get(this.parsePtr()) < self.external.c.memory.get(this.parseEnd()) && self.external.c.memory.get(self.external.c.memory.get(this.parsePtr())) as i32 != b'<' as i32 && self.external.c.memory.get(self.external.c.memory.get(this.parsePtr())) as i32 != b'&' as i32 {
                    self.external.c.memory.set(this.parsePtr(), self.external.c.memory.get(this.parsePtr()).at(1));
                }
                self.GString_append_4(data, start, self.external.c.memory.get(this.parsePtr()).since(start) as i32);
            }
        }
        let value = self.ZxCharData_new(data, 1).cast::<ZxNode>();
        self.ZxNode_addChild_virtual(par.cast::<ZxNode>(), value);
    }

    fn ZxComment_init(&mut self, this: Ptr<ZxComment>, textA: Ptr<GString>) {
        self.ZxNode_init(this.cast::<ZxNode>());
        self.external.c.memory.set(this.cast::<ZxNode>().class(), 102);
        self.external.c.memory.set(this.text(), textA);
    }

    fn ZxPI_init(&mut self, this: Ptr<ZxPI>, targetA: Ptr<GString>, textA: Ptr<GString>) {
        self.ZxNode_init(this.cast::<ZxNode>());
        self.external.c.memory.set(this.cast::<ZxNode>().class(), 103);
        self.external.c.memory.set(this.target(), targetA);
        self.external.c.memory.set(this.text(), textA);
    }

    pub(crate) fn ZxAttr_drop(&mut self, this: Ptr<ZxAttr>) {
        self.GString_delete(self.external.c.memory.get(this.name()));
        self.GString_delete(self.external.c.memory.get(this.value()));
    }

    fn ZxAttr_init(&mut self, this: Ptr<ZxAttr>, nameA: Ptr<GString>, valueA: Ptr<GString>) {
        self.external.c.memory.set(this.name(), nameA);
        self.external.c.memory.set(this.value(), valueA);
        self.external.c.memory.set(this.parent(), Ptr::null());
        self.external.c.memory.set(this.next(), Ptr::null());
    }

    pub(crate) fn ZxCharData_drop(&mut self, this: Ptr<ZxCharData>) {
        self.external.c.memory.set(this.cast::<ZxNode>().class(), 104);
        self.GString_delete(self.external.c.memory.get(this.data()));
        self.ZxNode_drop(this.cast::<ZxNode>());
    }

    fn ZxCharData_new(&mut self, dataA: Ptr<GString>, parsedA: u8) -> Ptr<ZxCharData> {
        let made: Ptr<ZxCharData> = self.external.c.memory.malloc(56).cast::<ZxCharData>();
        self.ZxCharData_init(made, dataA, parsedA);
        made
    }

    fn ZxCharData_init(&mut self, this: Ptr<ZxCharData>, dataA: Ptr<GString>, parsedA: u8) {
        self.ZxNode_init(this.cast::<ZxNode>());
        self.external.c.memory.set(this.cast::<ZxNode>().class(), 104);
        self.external.c.memory.set(this.data(), dataA);
        self.external.c.memory.set(this.parsed(), parsedA);
    }
}
