//! From `pdftoepdf`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;
use pascal_rt::across;

impl Tex {
    pub(crate) fn epdf_check_mem(&mut self) {
        if self.external.c.isInit != 0 {
            let mut p: Ptr<PdfDocument> = Ptr::null();
            let mut n: Ptr<PdfDocument> = Ptr::null();
            p = self.external.c.memory.get(self.external.c.pdfDocuments);
            while !p.is_null() {
                n = self.external.c.memory.get(p.next());
                self.delete_document(p);
                p = n;
            }
            self.GlobalParams_delete(self.external.c.globalParams);
        }
    }

    pub(crate) fn epdf_delete(&mut self) {
        let pdf_doc: Ptr<PdfDocument> = self.external.c.epdf_doc.cast::<PdfDocument>();
        self.external.c.xref = self.external.c.memory.get(pdf_doc.xref());
        if self.external.c.memory.get(pdf_doc.occurences()) < 0 {
            self.delete_document(pdf_doc);
        }
    }

    pub(crate) fn read_pdf_info(&mut self, image_name: Ptr<i8>, page_name: Ptr<i8>, mut page_num: i32, pagebox_spec: i32, major_pdf_version_wanted: i32, minor_pdf_version_wanted: i32, pdf_inclusion_errorlevel: i32) -> i32 {
        let frame = self.external.c.memory.enter();
        let msg = self.external.c.memory.local::<i8>(76);
        let name = self.external.c.memory.local::<GString>(1);
        let ref_ = self.external.c.memory.local::<Ref>(1);
        let mut pdf_doc: Ptr<PdfDocument> = Ptr::null();
        let mut page: Ptr<Page> = Ptr::null();
        let mut pagebox: Ptr<PDFRectangle> = Ptr::null();
        let mut pdf_version_found: f32 = 0.0;
        let mut pdf_version_wanted: f32 = 0.0;
        if self.external.c.isInit == 0 {
            self.external.c.globalParams = self.GlobalParams_new(Ptr::null());
            self.GlobalParams_setErrQuiet(self.external.c.globalParams, 0);
            self.external.c.isInit = 1;
        }
        pdf_doc = self.find_add_document(image_name);
        self.external.c.epdf_doc = pdf_doc.cast::<Void>();
        pdf_version_found = self.PDFDoc_getPDFVersion(self.external.c.memory.get(pdf_doc.doc())) as f32;
        pdf_version_wanted = (major_pdf_version_wanted as f64 + minor_pdf_version_wanted as f64 * 0.10000000000000001) as f32;
        if pdf_version_found as f64 > pdf_version_wanted as f64 + 0.01 {
            self.external.c.memory.strncpy(msg, c!(b"PDF inclusion: found PDF version <%.1f>, but at most version <%.1f> allowed"), 76);
            if pdf_inclusion_errorlevel > 0 {
                self.pdftex_fail(msg, &[(pdf_version_found as f64).into(), (pdf_version_wanted as f64).into()]);
            } else if pdf_inclusion_errorlevel < 0 {

            } else {
                self.pdftex_warn(msg, &[(pdf_version_found as f64).into(), (pdf_version_wanted as f64).into()]);
            }
        }
        let value = self.PDFDoc_getCatalog(self.external.c.memory.get(pdf_doc.doc()));
        self.external.c.epdf_num_pages = self.Catalog_getNumPages(value);
        if !page_name.is_null() {
            self.GString_init_2(name, page_name);
            let link: Ptr<LinkDest> = self.PDFDoc_findDest(self.external.c.memory.get(pdf_doc.doc()), name);
            if link.is_null() || self.LinkDest_isOk(link) == 0 {
                self.pdftex_fail(c!(b"PDF inclusion: invalid destination <%s>"), &[page_name.into()]);
            }
            self.LinkDest_getPageRef(link, ref_);
            let value_2 = self.PDFDoc_getCatalog(self.external.c.memory.get(pdf_doc.doc()));
            page_num = self.Catalog_findPage(value_2, self.external.c.memory.get(ref_.num()), self.external.c.memory.get(ref_.gen_()));
            if page_num == 0 {
                self.pdftex_fail(c!(b"PDF inclusion: destination is not a page <%s>"), &[page_name.into()]);
            }
            self.external.c.memory.free(link.cast::<Void>());
            self.GString_drop(name);
        } else if page_num <= 0 || page_num > self.external.c.epdf_num_pages {
            self.pdftex_fail(c!(b"PDF inclusion: required page does not exist <%i>"), &[self.external.c.epdf_num_pages.into()]);
        }
        let value_3 = self.PDFDoc_getCatalog(self.external.c.memory.get(pdf_doc.doc()));
        page = self.Catalog_getPage(value_3, page_num);
        pagebox = self.get_pagebox(page, pagebox_spec);
        if self.external.c.memory.get(pagebox.x2()) > self.external.c.memory.get(pagebox.x1()) {
            self.external.c.epdf_orig_x = self.external.c.memory.get(pagebox.x1()) as f32;
            self.external.c.epdf_width = (self.external.c.memory.get(pagebox.x2()) - self.external.c.memory.get(pagebox.x1())) as f32;
        } else {
            self.external.c.epdf_orig_x = self.external.c.memory.get(pagebox.x2()) as f32;
            self.external.c.epdf_width = (self.external.c.memory.get(pagebox.x1()) - self.external.c.memory.get(pagebox.x2())) as f32;
        }
        if self.external.c.memory.get(pagebox.y2()) > self.external.c.memory.get(pagebox.y1()) {
            self.external.c.epdf_orig_y = self.external.c.memory.get(pagebox.y1()) as f32;
            self.external.c.epdf_height = (self.external.c.memory.get(pagebox.y2()) - self.external.c.memory.get(pagebox.y1())) as f32;
        } else {
            self.external.c.epdf_orig_y = self.external.c.memory.get(pagebox.y2()) as f32;
            self.external.c.epdf_height = (self.external.c.memory.get(pagebox.y1()) - self.external.c.memory.get(pagebox.y2())) as f32;
        }
        self.external.c.epdf_rotate = (self.Page_getRotate(page) % 360) as f32;
        if self.external.c.epdf_rotate < 0.0 {
            self.external.c.epdf_rotate += 360.0;
        }
        if !self.Page_getGroup(page).is_null() {
            self.external.c.epdf_has_page_group = 1;
        } else {
            self.external.c.epdf_has_page_group = 0;
        }
        let value_4 = self.PDFDoc_getXRef(self.external.c.memory.get(pdf_doc.doc()));
        self.external.c.memory.set(pdf_doc.xref(), value_4);
        let result = page_num;
        self.external.c.memory.leave(frame);
        result
    }

    pub(crate) fn write_epdf(&mut self) {
        let frame = self.external.c.memory.enter();
        let temporary = self.external.c.memory.local::<Ref>(1);
        let contents = self.external.c.memory.local::<PdfObject>(1);
        let obj1 = self.external.c.memory.local::<PdfObject>(1);
        let obj2 = self.external.c.memory.local::<PdfObject>(1);
        let pageObj = self.external.c.memory.local::<PdfObject>(1);
        let dictObj = self.external.c.memory.local::<PdfObject>(1);
        let groupDict = self.external.c.memory.local::<PdfObject>(1);
        let info = self.external.c.memory.local::<Object>(1);
        let s = self.external.c.memory.local::<i8>(256);
        let scale = self.external.c.memory.local::<f64>(6);
        let contentsobj = self.external.c.memory.local::<Object>(1);
        let mut page: Ptr<Page> = Ptr::null();
        let mut pageRef: Ptr<Ref> = Ptr::null();
        let mut pageDict: Ptr<Dict> = Ptr::null();
        self.PdfObject_init(contents);
        self.PdfObject_init(obj1);
        self.PdfObject_init(obj2);
        self.PdfObject_init(pageObj);
        self.PdfObject_init(dictObj);
        self.PdfObject_init(groupDict);
        let mut writeSepGroup: u8 = 0;
        self.Object_init(info);
        let mut key: Ptr<i8> = Ptr::null();
        let mut i: i32 = 0;
        let mut l: i32 = 0;
        let mut rotate: i32 = 0;
        self.external.c.memory.set(scale.at(0), 0.0);
        self.external.c.memory.set(scale.at(1), 0.0);
        self.external.c.memory.set(scale.at(2), 0.0);
        self.external.c.memory.set(scale.at(3), 0.0);
        self.external.c.memory.set(scale.at(4), 0.0);
        self.external.c.memory.set(scale.at(5), 0.0);
        let mut writematrix: u8 = 0;
        let suppress_ptex_info: i32 = self.equivalents.get_pdf_suppress_ptex_info();
        let pdf_doc: Ptr<PdfDocument> = self.external.c.epdf_doc.cast::<PdfDocument>();
        self.external.c.memory.set(pdf_doc.occurences(), self.external.c.memory.get(pdf_doc.occurences()) - 1);
        self.external.c.xref = self.external.c.memory.get(pdf_doc.xref());
        self.external.c.inObjList = self.external.c.memory.get(pdf_doc.inObjList());
        self.external.c.encodingList = Ptr::null();
        let value = self.PDFDoc_getCatalog(self.external.c.memory.get(pdf_doc.doc()));
        page = self.Catalog_getPage(value, self.external.c.epdf_selected_page);
        let value_2 = self.PDFDoc_getCatalog(self.external.c.memory.get(pdf_doc.doc()));
        pageRef = self.Catalog_getPageRef(value_2, self.external.c.epdf_selected_page);
        let value_3 = self.PdfObject_address(pageObj);
        self.XRef_fetch(self.external.c.xref, self.external.c.memory.get(pageRef.num()), self.external.c.memory.get(pageRef.gen_()), value_3, 0);
        let value_4 = self.PdfObject_arrow(pageObj);
        pageDict = self.Object_getDict(value_4);
        rotate = self.Page_getRotate(page);
        let mut pagebox: Ptr<PDFRectangle> = Ptr::null();
        self.pdf_puts(c!(b"/Type /XObject\n"));
        self.pdf_puts(c!(b"/Subtype /Form\n"));
        self.pdf_puts(c!(b"/FormType 1\n"));
        if suppress_ptex_info & 2 == 0 {
            let value_5 = self.external.c.memory.strlen(self.external.c.memory.get(pdf_doc.file_name())) as i32;
            let value_6 = self.convertStringToPDFString(self.external.c.memory.get(pdf_doc.file_name()), value_5);
            self.pdf_printf(c!(b"/%s.FileName (%s)\n"), &[c!(b"PTEX").into(), value_6.into()]);
        }
        if suppress_ptex_info & 4 == 0 {
            self.pdf_printf(c!(b"/%s.PageNumber %i\n"), &[c!(b"PTEX").into(), self.external.c.epdf_selected_page.into()]);
        }
        if suppress_ptex_info & 8 == 0 {
            self.PDFDoc_getDocInfoNF(self.external.c.memory.get(pdf_doc.doc()), info);
            if self.Object_isRef(info) != 0 {
                self.pdf_printf(c!(b"/%s.InfoDict "), &[c!(b"PTEX").into()]);
                self.Object_getRef(info, temporary);
                let value_7 = self.addInObj(2, temporary, Ptr::null(), 0);
                self.pdf_printf(c!(b"%d 0 R\n"), &[value_7.into()]);
            }
        }
        pagebox = self.get_pagebox(page, self.external.c.epdf_page_box);
        if rotate != 0 {
            if rotate % 90 == 0 {
                self.tex_printf(c!(b", page is rotated %d degrees"), &[rotate.into()]);
                match rotate {
                    90 => {
                        self.external.c.memory.set(scale.at(1), -1.0);
                        self.external.c.memory.set(scale.at(2), 1.0);
                        self.external.c.memory.set(scale.at(4), self.external.c.memory.get(pagebox.x1()) - self.external.c.memory.get(pagebox.y1()));
                        self.external.c.memory.set(scale.at(5), self.external.c.memory.get(pagebox.y1()) + self.external.c.memory.get(pagebox.x2()));
                        writematrix = 1;
                    }
                    180 => {
                        let value_8 = -1.0;
                        self.external.c.memory.set(scale.at(3), value_8);
                        self.external.c.memory.set(scale, value_8);
                        self.external.c.memory.set(scale.at(4), self.external.c.memory.get(pagebox.x1()) + self.external.c.memory.get(pagebox.x2()));
                        self.external.c.memory.set(scale.at(5), self.external.c.memory.get(pagebox.y1()) + self.external.c.memory.get(pagebox.y2()));
                        writematrix = 1;
                    }
                    270 => {
                        self.external.c.memory.set(scale.at(1), 1.0);
                        self.external.c.memory.set(scale.at(2), -1.0);
                        self.external.c.memory.set(scale.at(4), self.external.c.memory.get(pagebox.x1()) + self.external.c.memory.get(pagebox.y2()));
                        self.external.c.memory.set(scale.at(5), self.external.c.memory.get(pagebox.y1()) - self.external.c.memory.get(pagebox.x1()));
                        writematrix = 1;
                    }
                    _ => {}
                }
                if writematrix != 0 {
                    self.external.c.memory.sprintf(s, c!(b"/Matrix [%.8f %.8f %.8f %.8f %.8f %.8f]\n"), &[self.external.c.memory.get(scale).into(), self.external.c.memory.get(scale.at(1)).into(), self.external.c.memory.get(scale.at(2)).into(), self.external.c.memory.get(scale.at(3)).into(), self.external.c.memory.get(scale.at(4)).into(), self.external.c.memory.get(scale.at(5)).into()]);
                    let value_9 = self.stripzeros(s);
                    self.pdf_puts(value_9);
                }
            }
        }
        self.external.c.memory.sprintf(s, c!(b"/BBox [%.8f %.8f %.8f %.8f]\n"), &[self.external.c.memory.get(pagebox.x1()).into(), self.external.c.memory.get(pagebox.y1()).into(), self.external.c.memory.get(pagebox.x2()).into(), self.external.c.memory.get(pagebox.y2()).into()]);
        let value_10 = self.stripzeros(s);
        self.pdf_puts(value_10);
        let value_11 = self.PdfObject_address(dictObj);
        self.Dict_lookupNF(pageDict, c!(b"Metadata"), value_11);
        let value_12 = self.PdfObject_arrow(dictObj);
        if self.Object_isNull(value_12) == 0 && {
            let value_13 = self.PdfObject_arrow(dictObj);
            self.Object_isRef(value_13) == 0
        } {
            self.pdftex_warn(c!(b"PDF inclusion: /Metadata must be indirect object"), &[]);
        }
        i = 0;
        while !self.external.c.memory.get(self.external.c.write_epdf_pageDictKeys.at(i)).is_null() {
            let value_14 = self.PdfObject_address(dictObj);
            self.Dict_lookupNF(pageDict, self.external.c.memory.get(self.external.c.write_epdf_pageDictKeys.at(i)), value_14);
            let value_15 = self.PdfObject_arrow(dictObj);
            if self.Object_isNull(value_15) == 0 {
                self.pdf_newline();
                self.pdf_printf(c!(b"/%s "), &[self.external.c.memory.get(self.external.c.write_epdf_pageDictKeys.at(i)).into()]);
                let value_16 = self.PdfObject_address(dictObj);
                self.copyObject(value_16);
            }
            i += 1;
        }
        let value_17 = self.PdfObject_address(dictObj);
        self.Dict_lookupNF(pageDict, c!(b"Group"), value_17);
        let value_18 = self.PdfObject_arrow(dictObj);
        if self.Object_isNull(value_18) == 0 {
            if self.pdf_output.pdf_page_group_val == 0 {
                if self.equivalents.get_pdf_suppress_warning_page_group() == 0 {
                    self.pdftex_warn(c!(b"PDF inclusion: multiple pdfs with page group included in a single page"), &[]);
                }
                self.pdf_newline();
                self.pdf_puts(c!(b"/Group "));
                let value_19 = self.PdfObject_address(dictObj);
                self.copyObject(value_19);
            } else {
                let value_20 = self.PdfObject_address(dictObj);
                self.Dict_lookup(pageDict, c!(b"Group"), value_20, 0);
                let value_21 = self.PdfObject_arrow(dictObj);
                if self.Object_isDict(value_21) == 0 {
                    self.pdftex_fail(c!(b"PDF inclusion: /Group dict missing"), &[]);
                }
                writeSepGroup = 1;
                let value_22 = self.Page_getGroup(page);
                self.initDictFromDict(groupDict, value_22);
                self.pdf_printf(c!(b"/Group %ld 0 R\n"), &[(self.pdf_output.pdf_page_group_val as i64).into()]);
            }
        }
        if self.Page_getResourceDict(page).is_null() {
            self.pdftex_warn(c!(b"PDF inclusion: /Resources missing. 'This practice is not recommended' (PDF Ref)"), &[]);
        } else {
            let value_23 = self.Page_getResourceDict(page);
            self.initDictFromDict(obj1, value_23);
            let value_24 = self.PdfObject_arrow(obj1);
            if self.Object_isDict(value_24) == 0 {
                let value_25 = self.PdfObject_arrow(obj1);
                let value_26 = self.Object_getTypeName(value_25);
                self.pdftex_fail(c!(b"PDF inclusion: invalid resources dict type <%s>"), &[value_26.into()]);
            }
            self.pdf_newline();
            self.pdf_puts(c!(b"/Resources <<\n"));
            i = 0;
            let value_27 = self.PdfObject_arrow(obj1);
            l = self.Object_dictGetLength(value_27);
            while i < l {
                let value_28 = self.PdfObject_arrow(obj1);
                let value_29 = self.PdfObject_address(obj2);
                self.Object_dictGetVal(value_28, i, value_29);
                let value_30 = self.PdfObject_arrow(obj1);
                key = self.Object_dictGetKey(value_30, i);
                if self.external.c.memory.strcmp(c!(b"Font"), key) == 0 {
                    let value_31 = self.PdfObject_address(obj2);
                    self.copyFontResources(value_31);
                } else if self.external.c.memory.strcmp(c!(b"ProcSet"), key) == 0 {
                    let value_32 = self.PdfObject_address(obj2);
                    self.copyProcSet(value_32);
                } else {
                    let value_33 = self.PdfObject_address(obj2);
                    self.copyOtherResources(value_33, key);
                }
                i += 1;
            }
            self.pdf_puts(c!(b">>\n"));
        }
        let value_34 = self.PdfObject_address(contents);
        self.Page_getContents(page, value_34);
        let value_35 = self.PdfObject_arrow(contents);
        if self.Object_isStream(value_35) != 0 {
            let value_36 = self.PdfObject_arrow(contents);
            let value_37 = self.Object_streamGetDict(value_36);
            let value_38 = self.PdfObject_address(obj1);
            self.Dict_lookup(value_37, c!(b"F"), value_38, 0);
            let value_39 = self.PdfObject_arrow(obj1);
            if self.Object_isNull(value_39) == 0 {
                self.pdftex_fail(c!(b"PDF inclusion: Unsupported external stream"), &[]);
            }
            let value_40 = self.PdfObject_arrow(contents);
            let value_41 = self.Object_streamGetDict(value_40);
            let value_42 = self.PdfObject_address(obj1);
            self.Dict_lookup(value_41, c!(b"Length"), value_42, 0);
            let value_43 = self.PdfObject_arrow(obj1);
            assert!(self.Object_isNull(value_43) == 0);
            self.pdf_puts(c!(b"/Length "));
            let value_44 = self.PdfObject_address(obj1);
            self.copyObject(value_44);
            self.pdf_puts(c!(b"\n"));
            let value_45 = self.PdfObject_arrow(contents);
            let value_46 = self.Object_streamGetDict(value_45);
            let value_47 = self.PdfObject_address(obj1);
            self.Dict_lookup(value_46, c!(b"Filter"), value_47, 0);
            let value_48 = self.PdfObject_arrow(obj1);
            if self.Object_isNull(value_48) == 0 {
                self.pdf_puts(c!(b"/Filter "));
                let value_49 = self.PdfObject_address(obj1);
                self.copyObject(value_49);
                self.pdf_puts(c!(b"\n"));
                let value_50 = self.PdfObject_arrow(contents);
                let value_51 = self.Object_streamGetDict(value_50);
                let value_52 = self.PdfObject_address(obj1);
                self.Dict_lookup(value_51, c!(b"DecodeParms"), value_52, 0);
                let value_53 = self.PdfObject_arrow(obj1);
                if self.Object_isNull(value_53) == 0 {
                    self.pdf_puts(c!(b"/DecodeParms "));
                    let value_54 = self.PdfObject_address(obj1);
                    self.copyObject(value_54);
                    self.pdf_puts(c!(b"\n"));
                }
            }
            self.pdf_puts(c!(b">>\nstream\n"));
            let value_55 = self.PdfObject_arrow(contents);
            let value_56 = self.Object_getStream(value_55);
            let value_57 = self.Stream_getUndecodedStream_virtual(value_56);
            self.copyStream(value_57);
            across(self.pdf_end_stream());
        } else {
            let value_58 = self.PdfObject_arrow(contents);
            if self.Object_isArray(value_58) != 0 {
                across(self.pdf_begin_stream());
                i = 0;
                let value_59 = self.PdfObject_arrow(contents);
                l = self.Object_arrayGetLength(value_59);
                while i < l {
                    self.Object_init(contentsobj);
                    let value_60 = self.PdfObject_arrow(contents);
                    let value_61 = self.Object_arrayGet(value_60, i, contentsobj, 0);
                    let value_62 = self.Object_getStream(value_61);
                    self.copyStream(value_62);
                    self.Object_free(contentsobj);
                    if i < l - 1 {
                        self.pdf_newline();
                    }
                    i += 1;
                }
                across(self.pdf_end_stream());
            } else {
                across(self.pdf_begin_stream());
                across(self.pdf_end_stream());
            }
        }
        self.writeRefs();
        self.writeEncodings();
        if writeSepGroup != 0 {
            across(self.pdf_begin_obj(self.pdf_output.pdf_page_group_val, 2));
            let value_63 = self.PdfObject_address(groupDict);
            self.copyObject(value_63);
            self.pdf_puts(c!(b"\n"));
            across(self.pdf_end_obj());
            self.pdf_output.pdf_page_group_val = 0;
        }
        self.external.c.memory.set(pdf_doc.inObjList(), self.external.c.inObjList);
        self.external.c.memory.set(pdf_doc.xref(), self.external.c.xref);
        self.PdfObject_drop(groupDict);
        self.PdfObject_drop(dictObj);
        self.PdfObject_drop(pageObj);
        self.PdfObject_drop(obj2);
        self.PdfObject_drop(obj1);
        self.PdfObject_drop(contents);
        self.external.c.memory.leave(frame);
    }

    fn delete_document(&mut self, pdf_doc: Ptr<PdfDocument>) {
        let mut p: Ptr<Ptr<PdfDocument>> = self.external.c.pdfDocuments;
        while !self.external.c.memory.get(p).is_null() && self.external.c.memory.get(p) != pdf_doc {
            p = self.external.c.memory.get(p).next();
        }
        if self.external.c.memory.get(p).is_null() {
            return;
        }
        self.external.c.memory.set(p, self.external.c.memory.get(pdf_doc.next()));
        let mut r: Ptr<InObj> = Ptr::null();
        let mut n: Ptr<InObj> = Ptr::null();
        r = self.external.c.memory.get(pdf_doc.inObjList());
        while !r.is_null() {
            n = self.external.c.memory.get(r.next());
            self.external.c.memory.free(r.cast::<Void>());
            r = n;
        }
        self.external.c.xref = self.external.c.memory.get(pdf_doc.xref());
        self.PDFDoc_delete(self.external.c.memory.get(pdf_doc.doc()));
        loop {
            if !self.external.c.memory.get(pdf_doc.file_name()).is_null() {
                self.external.c.memory.free(self.external.c.memory.get(pdf_doc.file_name()).cast::<Void>());
            }
            self.external.c.memory.set(pdf_doc.file_name(), Ptr::null());
            if !false {
                break;
            }
        }
        self.external.c.memory.free(pdf_doc.cast::<Void>());
    }

    fn GlobalParams_delete(&mut self, object: Ptr<GlobalParams>) {
        if !object.is_null() {
            self.GlobalParams_drop(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    fn find_add_document(&mut self, file_name: Ptr<i8>) -> Ptr<PdfDocument> {
        let mut p: Ptr<PdfDocument> = self.external.c.memory.get(self.external.c.pdfDocuments);
        while !p.is_null() && self.external.c.memory.strcmp(self.external.c.memory.get(p.file_name()), file_name) != 0 {
            p = self.external.c.memory.get(p.next());
        }
        if !p.is_null() {
            self.external.c.xref = self.external.c.memory.get(p.xref());
            self.external.c.memory.set(p.occurences(), self.external.c.memory.get(p.occurences()) + 1);
            return p;
        }
        p = self.external.c.memory.malloc(48).cast::<PdfDocument>();
        let value = self.external.c.memory.xstrdup(file_name);
        self.external.c.memory.set(p.file_name(), value);
        self.external.c.xref = Ptr::null();
        self.external.c.memory.set(p.xref(), self.external.c.xref);
        self.external.c.memory.set(p.occurences(), 0);
        let docName: Ptr<GString> = self.GString_new_2(self.external.c.memory.get(p.file_name()));
        let value_2 = self.PDFDoc_new(docName, Ptr::null(), Ptr::null(), Ptr::null());
        self.external.c.memory.set(p.doc(), value_2);
        if self.PDFDoc_isOk(self.external.c.memory.get(p.doc())) == 0 || self.PDFDoc_okToPrint(self.external.c.memory.get(p.doc()), 0) == 0 {
            self.pdftex_fail(c!(b"xpdf: reading PDF image failed"), &[]);
        }
        self.external.c.memory.set(p.inObjList(), Ptr::null());
        self.external.c.memory.set(p.next(), self.external.c.memory.get(self.external.c.pdfDocuments));
        self.external.c.memory.set(self.external.c.pdfDocuments, p);
        p
    }

    fn PDFDoc_getPDFVersion(&mut self, this: Ptr<PDFDoc>) -> f64 {
        self.external.c.memory.get(this.pdfVersion())
    }

    pub(crate) fn PDFDoc_getCatalog(&mut self, this: Ptr<PDFDoc>) -> Ptr<Catalog> {
        self.external.c.memory.get(this.catalog())
    }

    pub(crate) fn Catalog_getNumPages(&mut self, this: Ptr<Catalog>) -> i32 {
        self.external.c.memory.get(this.numPages())
    }

    fn PDFDoc_findDest(&mut self, this: Ptr<PDFDoc>, name: Ptr<GString>) -> Ptr<LinkDest> {
        self.Catalog_findDest(self.external.c.memory.get(this.catalog()), name)
    }

    pub(crate) fn LinkDest_isOk(&mut self, this: Ptr<LinkDest>) -> i32 {
        self.external.c.memory.get(this.ok())
    }

    fn LinkDest_getPageRef(&mut self, this: Ptr<LinkDest>, result: Ptr<Ref>) {
        self.external.c.memory.copy(result, this.either().pageRef());
    }

    fn get_pagebox(&mut self, page: Ptr<Page>, pagebox_spec: i32) -> Ptr<PDFRectangle> {
        if pagebox_spec == self.pdf_objects.pdf_box_spec_media {
            return self.Page_getMediaBox(page);
        } else if pagebox_spec == self.pdf_objects.pdf_box_spec_crop {
            return self.Page_getCropBox(page);
        } else if pagebox_spec == self.pdf_objects.pdf_box_spec_bleed {
            return self.Page_getBleedBox(page);
        } else if pagebox_spec == self.pdf_objects.pdf_box_spec_trim {
            return self.Page_getTrimBox(page);
        } else if pagebox_spec == self.pdf_objects.pdf_box_spec_art {
            return self.Page_getArtBox(page);
        } else {
            self.pdftex_fail(c!(b"PDF inclusion: unknown value of pagebox spec (%i)"), &[pagebox_spec.into()]);
        }
        self.Page_getMediaBox(page)
    }

    fn Page_getRotate(&mut self, this: Ptr<Page>) -> i32 {
        self.PageAttrs_getRotate(self.external.c.memory.get(this.attrs()))
    }

    fn Page_getGroup(&mut self, this: Ptr<Page>) -> Ptr<Dict> {
        self.PageAttrs_getGroup(self.external.c.memory.get(this.attrs()))
    }

    pub(crate) fn PDFDoc_getXRef(&mut self, this: Ptr<PDFDoc>) -> Ptr<XRef> {
        self.external.c.memory.get(this.xref())
    }

    fn PdfObject_init(&mut self, this: Ptr<PdfObject>) {
        self.Object_init(this.iObject());
    }

    pub(crate) fn Object_init(&mut self, this: Ptr<Object>) {
        self.external.c.memory.set(this.type_(), 13);
    }

    fn PdfObject_address(&mut self, this: Ptr<PdfObject>) -> Ptr<Object> {
        this.iObject()
    }

    fn PdfObject_arrow(&mut self, this: Ptr<PdfObject>) -> Ptr<Object> {
        this.iObject()
    }

    pub(crate) fn Object_getDict(&mut self, this: Ptr<Object>) -> Ptr<Dict> {
        self.external.c.memory.get(this.either().dict())
    }

    fn PDFDoc_getDocInfoNF(&mut self, this: Ptr<PDFDoc>, obj: Ptr<Object>) -> Ptr<Object> {
        self.XRef_getDocInfoNF(self.external.c.memory.get(this.xref()), obj)
    }

    pub(crate) fn Object_isRef(&mut self, this: Ptr<Object>) -> i32 {
        i32::from(self.external.c.memory.get(this.type_()) as i32 == 9)
    }

    pub(crate) fn Object_getRef(&mut self, this: Ptr<Object>, result: Ptr<Ref>) {
        self.external.c.memory.copy(result, this.either().ref_());
    }

    fn addInObj(&mut self, type_: u32, ref_from: Ptr<Ref>, fd: Ptr<FdEntry>, e: i32) -> i32 {
        let frame = self.external.c.memory.enter();
        let ref_ = self.external.c.memory.local::<Ref>(1);
        self.external.c.memory.copy(ref_, ref_from);
        let mut p: Ptr<InObj> = Ptr::null();
        let mut q: Ptr<InObj> = Ptr::null();
        let n: Ptr<InObj> = self.external.c.memory.malloc(48).cast::<InObj>();
        if self.external.c.memory.get(ref_.num()) == 0 {
            self.pdftex_fail(c!(b"PDF inclusion: invalid reference"), &[]);
        }
        self.external.c.memory.copy(n.ref_(), ref_);
        self.external.c.memory.set(n.type_(), type_);
        self.external.c.memory.set(n.next(), Ptr::null());
        self.external.c.memory.set(n.fd(), fd);
        self.external.c.memory.set(n.enc_objnum(), e);
        self.external.c.memory.set(n.written(), 0);
        if self.external.c.inObjList.is_null() {
            self.external.c.inObjList = n;
        } else {
            p = self.external.c.inObjList;
            while !p.is_null() {
                if self.external.c.memory.get(p.ref_().num()) == self.external.c.memory.get(ref_.num()) && self.external.c.memory.get(p.ref_().gen_()) == self.external.c.memory.get(ref_.gen_()) {
                    self.external.c.memory.free(n.cast::<Void>());
                    let result = self.external.c.memory.get(p.num());
                    self.external.c.memory.leave(frame);
                    return result;
                }
                q = p;
                p = self.external.c.memory.get(p.next());
            }
            self.external.c.memory.set(q.next(), n);
        }
        if type_ as i32 == 1 {
            let value = self.get_fd_objnum(fd);
            self.external.c.memory.set(n.num(), value);
        } else {
            let value_2 = across(self.pdf_new_objnum());
            self.external.c.memory.set(n.num(), value_2);
        }
        let result_2 = self.external.c.memory.get(n.num());
        self.external.c.memory.leave(frame);
        result_2
    }

    pub(crate) fn Object_isNull(&mut self, this: Ptr<Object>) -> i32 {
        i32::from(self.external.c.memory.get(this.type_()) as i32 == 5)
    }

    fn copyObject(&mut self, obj: Ptr<Object>) {
        let frame = self.external.c.memory.enter();
        let obj1 = self.external.c.memory.local::<PdfObject>(1);
        let ref_ = self.external.c.memory.local::<Ref>(1);
        self.PdfObject_init(obj1);
        let mut i: i32 = 0;
        let mut l: i32 = 0;
        let mut c: i32 = 0;
        let mut p: Ptr<i8> = Ptr::null();
        let mut s: Ptr<GString> = Ptr::null();
        if self.Object_isBool(obj) != 0 {
            let value = if self.Object_getBool(obj) != 0 { c!(b"true") } else { c!(b"false") };
            self.pdf_printf(c!(b"%s"), &[value.into()]);
        } else if self.Object_isInt(obj) != 0 {
            let value_2 = self.Object_getInt(obj);
            self.pdf_printf(c!(b"%i"), &[value_2.into()]);
        } else if self.Object_isReal(obj) != 0 {
            let value_3 = self.Object_getReal(obj);
            let value_4 = self.convertNumToPDF(value_3);
            self.pdf_printf(c!(b"%s"), &[value_4.into()]);
        } else if self.Object_isNum(obj) != 0 {
            let value_5 = self.Object_getNum(obj);
            let value_6 = self.convertNumToPDF(value_5);
            self.pdf_printf(c!(b"%s"), &[value_6.into()]);
        } else if self.Object_isString(obj) != 0 {
            s = self.Object_getString(obj);
            p = self.GString_getCString(s);
            l = self.GString_getLength(s);
            if self.external.c.memory.strlen(p) == l as u32 as u64 {
                self.pdf_puts(c!(b"("));
                while self.external.c.memory.get(p) as i32 != 0 {
                    c = self.external.c.memory.get(p) as u8 as i32;
                    if c == b'(' as i32 || c == b')' as i32 || c == b'\\' as i32 {
                        self.pdf_printf(c!(b"\\%c"), &[c.into()]);
                    } else if c < 32 || c > 127 {
                        self.pdf_printf(c!(b"\\%03o"), &[c.into()]);
                    } else {
                        loop {
                            loop {
                                if (1 + self.pdf_output.pdf_ptr) as u32 > self.pdf_output.pdf_buf_size as u32 {
                                    if i32::from(self.pdf_output.pdf_os_mode) != 0 {
                                        across(self.pdf_output.pdf_os_get_os_buf(1));
                                    } else if 1 > self.pdf_output.pdf_buf_size as u32 {
                                        self.pdftex_fail(c!(b"PDF output buffer overflowed"), &[]);
                                    } else {
                                        across(self.pdf_flush());
                                    }
                                }
                                if !false {
                                    break;
                                }
                            }
                            let old = self.pdf_output.pdf_ptr;
                            self.pdf_output.pdf_ptr = old + 1;
                            let index = old;
                            self.pdf_buffer()[index as usize] = c as u8;
                            if !false {
                                break;
                            }
                        }
                    }
                    p = p.at(1);
                }
                self.pdf_puts(c!(b")"));
            } else {
                self.pdf_puts(c!(b"<"));
                i = 0;
                while i < l {
                    c = self.GString_getChar(s, i) as i32 & 255;
                    self.pdf_printf(c!(b"%.2x"), &[c.into()]);
                    i += 1;
                }
                self.pdf_puts(c!(b">"));
            }
        } else if self.Object_isName(obj) != 0 {
            let value_7 = self.Object_getName(obj);
            self.copyName(value_7);
        } else if self.Object_isNull(obj) != 0 {
            self.pdf_puts(c!(b"null"));
        } else if self.Object_isArray(obj) != 0 {
            self.pdf_puts(c!(b"["));
            i = 0;
            l = self.Object_arrayGetLength(obj);
            while i < l {
                let value_8 = self.PdfObject_address(obj1);
                self.Object_arrayGetNF(obj, i, value_8);
                let value_9 = self.PdfObject_arrow(obj1);
                if self.Object_isName(value_9) == 0 {
                    self.pdf_puts(c!(b" "));
                }
                let value_10 = self.PdfObject_address(obj1);
                self.copyObject(value_10);
                i += 1;
            }
            self.pdf_puts(c!(b"]"));
        } else if self.Object_isDict(obj) != 0 {
            self.pdf_puts(c!(b"<<\n"));
            self.copyDict(obj);
            self.pdf_puts(c!(b">>"));
        } else if self.Object_isStream(obj) != 0 {
            let value_11 = self.Object_streamGetDict(obj);
            self.initDictFromDict(obj1, value_11);
            self.pdf_puts(c!(b"<<\n"));
            let value_12 = self.PdfObject_address(obj1);
            self.copyDict(value_12);
            self.pdf_puts(c!(b">>\n"));
            self.pdf_puts(c!(b"stream\n"));
            let value_13 = self.Object_getStream(obj);
            let value_14 = self.Stream_getUndecodedStream_virtual(value_13);
            self.copyStream(value_14);
            self.pdf_puts(c!(b"\nendstream"));
        } else if self.Object_isRef(obj) != 0 {
            self.Object_getRef(obj, ref_);
            if self.external.c.memory.get(ref_.num()) == 0 {
                self.pdftex_fail(c!(b"PDF inclusion: reference to invalid object (is the included pdf broken?)"), &[]);
            } else {
                let value_15 = self.addInObj(2, ref_, Ptr::null(), 0);
                self.pdf_printf(c!(b"%d 0 R"), &[value_15.into()]);
            }
        } else {
            let value_16 = self.Object_getTypeName(obj);
            self.pdftex_fail(c!(b"PDF inclusion: type <%s> cannot be copied"), &[value_16.into()]);
        }
        self.PdfObject_drop(obj1);
        self.external.c.memory.leave(frame);
    }

    pub(crate) fn Object_isDict(&mut self, this: Ptr<Object>) -> i32 {
        i32::from(self.external.c.memory.get(this.type_()) as i32 == 7)
    }

    fn initDictFromDict(&mut self, obj: Ptr<PdfObject>, dict: Ptr<Dict>) {
        let frame = self.external.c.memory.enter();
        let obj1 = self.external.c.memory.local::<Object>(1);
        let value = self.PdfObject_arrow(obj);
        self.Object_initDict(value, self.external.c.xref);
        {
            let mut i: i32 = 0;
            let l: i32 = self.Dict_getLength(dict);
            while i < l {
                self.Object_init(obj1);
                let value_2 = self.PdfObject_arrow(obj);
                let value_3 = self.Dict_getKey(dict, i);
                let value_4 = self.copyString(value_3);
                let value_5 = self.Dict_getValNF(dict, i, obj1);
                self.Object_dictAdd(value_2, value_4, value_5);
                i += 1;
            }
        }
        self.external.c.memory.leave(frame);
    }

    fn Page_getResourceDict(&mut self, this: Ptr<Page>) -> Ptr<Dict> {
        self.PageAttrs_getResourceDict(self.external.c.memory.get(this.attrs()))
    }

    fn Object_dictGetLength(&mut self, this: Ptr<Object>) -> i32 {
        self.Dict_getLength(self.external.c.memory.get(this.either().dict()))
    }

    fn Object_dictGetVal(&mut self, this: Ptr<Object>, i: i32, obj: Ptr<Object>) -> Ptr<Object> {
        self.Dict_getVal(self.external.c.memory.get(this.either().dict()), i, obj)
    }

    fn Object_dictGetKey(&mut self, this: Ptr<Object>, i: i32) -> Ptr<i8> {
        self.Dict_getKey(self.external.c.memory.get(this.either().dict()), i)
    }

    fn copyFontResources(&mut self, obj: Ptr<Object>) {
        let frame = self.external.c.memory.enter();
        let fontRef = self.external.c.memory.local::<PdfObject>(1);
        self.PdfObject_init(fontRef);
        let mut i: i32 = 0;
        let mut l: i32 = 0;
        if self.Object_isDict(obj) == 0 {
            let value = self.Object_getTypeName(obj);
            self.pdftex_fail(c!(b"PDF inclusion: invalid font resources dict type <%s>"), &[value.into()]);
        }
        self.pdf_puts(c!(b"/Font << "));
        i = 0;
        l = self.Object_dictGetLength(obj);
        while i < l {
            let value_2 = self.PdfObject_address(fontRef);
            self.Object_dictGetValNF(obj, i, value_2);
            let value_3 = self.PdfObject_arrow(fontRef);
            if self.Object_isRef(value_3) != 0 {
                let value_4 = self.Object_dictGetKey(obj, i);
                let value_5 = self.PdfObject_address(fontRef);
                self.copyFont(value_4, value_5);
            } else {
                let value_6 = self.PdfObject_arrow(fontRef);
                if self.Object_isDict(value_6) != 0 {
                    let value_7 = self.Object_dictGetKey(obj, i);
                    self.copyName(value_7);
                    self.pdf_puts(c!(b" "));
                    let value_8 = self.PdfObject_address(fontRef);
                    self.copyObject(value_8);
                } else {
                    let value_9 = self.PdfObject_arrow(fontRef);
                    let value_10 = self.Object_getTypeName(value_9);
                    self.pdftex_fail(c!(b"PDF inclusion: invalid font in reference type <%s>"), &[value_10.into()]);
                }
            }
            i += 1;
        }
        self.pdf_puts(c!(b">>\n"));
        self.PdfObject_drop(fontRef);
        self.external.c.memory.leave(frame);
    }

    fn copyProcSet(&mut self, obj: Ptr<Object>) {
        let frame = self.external.c.memory.enter();
        let procset = self.external.c.memory.local::<PdfObject>(1);
        let mut i: i32 = 0;
        let mut l: i32 = 0;
        self.PdfObject_init(procset);
        if self.Object_isArray(obj) == 0 {
            let value = self.Object_getTypeName(obj);
            self.pdftex_fail(c!(b"PDF inclusion: invalid ProcSet array type <%s>"), &[value.into()]);
        }
        self.pdf_puts(c!(b"/ProcSet [ "));
        i = 0;
        l = self.Object_arrayGetLength(obj);
        while i < l {
            let value_2 = self.PdfObject_address(procset);
            self.Object_arrayGetNF(obj, i, value_2);
            let value_3 = self.PdfObject_arrow(procset);
            if self.Object_isName(value_3) == 0 {
                let value_4 = self.PdfObject_arrow(procset);
                let value_5 = self.Object_getTypeName(value_4);
                self.pdftex_fail(c!(b"PDF inclusion: invalid ProcSet entry type <%s>"), &[value_5.into()]);
            }
            let value_6 = self.PdfObject_arrow(procset);
            let value_7 = self.Object_getName(value_6);
            self.copyName(value_7);
            self.pdf_puts(c!(b" "));
            i += 1;
        }
        self.pdf_puts(c!(b"]\n"));
        self.PdfObject_drop(procset);
        self.external.c.memory.leave(frame);
    }

    fn copyOtherResources(&mut self, obj: Ptr<Object>, key: Ptr<i8>) {
        if self.external.c.memory.strcmp(c!(b"Subtype"), key) == 0 {
            if self.Object_isName(obj) == 0 {
                let value = self.Object_getTypeName(obj);
                self.pdftex_warn(c!(b"PDF inclusion: Subtype in Resources dict is not a name (key '%s', type <%s>); ignored."), &[key.into(), value.into()]);
                return;
            }
        } else if self.Object_isDict(obj) == 0 {
            let value_2 = self.Object_getTypeName(obj);
            self.pdftex_warn(c!(b"PDF inclusion: invalid other resource which is no dict (key '%s', type <%s>); ignored."), &[key.into(), value_2.into()]);
            return;
        }
        self.copyName(key);
        self.pdf_puts(c!(b" "));
        self.copyObject(obj);
    }

    fn Page_getContents(&mut self, this: Ptr<Page>, obj: Ptr<Object>) -> Ptr<Object> {
        self.Object_fetch(this.contents(), self.external.c.memory.get(this.xref()), obj, 0)
    }

    pub(crate) fn Object_isStream(&mut self, this: Ptr<Object>) -> i32 {
        i32::from(self.external.c.memory.get(this.type_()) as i32 == 8)
    }

    pub(crate) fn Object_streamGetDict(&mut self, this: Ptr<Object>) -> Ptr<Dict> {
        self.Stream_getDict_virtual(self.external.c.memory.get(this.either().stream()))
    }

    pub(crate) fn Object_getStream(&mut self, this: Ptr<Object>) -> Ptr<Stream> {
        self.external.c.memory.get(this.either().stream())
    }

    fn copyStream(&mut self, str: Ptr<Stream>) {
        let mut c: i32 = 0;
        let mut c2: i32 = 0;
        self.Stream_reset_virtual(str);
        while {
            c = self.Stream_getChar_virtual(str);
            c != -1
        } {
            loop {
                loop {
                    if (1 + self.pdf_output.pdf_ptr) as u32 > self.pdf_output.pdf_buf_size as u32 {
                        if i32::from(self.pdf_output.pdf_os_mode) != 0 {
                            across(self.pdf_output.pdf_os_get_os_buf(1));
                        } else if 1 > self.pdf_output.pdf_buf_size as u32 {
                            self.pdftex_fail(c!(b"PDF output buffer overflowed"), &[]);
                        } else {
                            across(self.pdf_flush());
                        }
                    }
                    if !false {
                        break;
                    }
                }
                let old = self.pdf_output.pdf_ptr;
                self.pdf_output.pdf_ptr = old + 1;
                let index = old;
                self.pdf_buffer()[index as usize] = c as u8;
                if !false {
                    break;
                }
            }
            c2 = c;
        }
        self.pdf_objects.pdf_last_byte = c2 as u8 as i32;
    }

    pub(crate) fn Object_isArray(&mut self, this: Ptr<Object>) -> i32 {
        i32::from(self.external.c.memory.get(this.type_()) as i32 == 6)
    }

    pub(crate) fn Object_arrayGetLength(&mut self, this: Ptr<Object>) -> i32 {
        self.Array_getLength(self.external.c.memory.get(this.either().array()))
    }

    pub(crate) fn Object_arrayGet(&mut self, this: Ptr<Object>, i: i32, obj: Ptr<Object>, recursion: i32) -> Ptr<Object> {
        self.Array_get(self.external.c.memory.get(this.either().array()), i, obj, recursion)
    }

    fn writeRefs(&mut self) {
        let frame = self.external.c.memory.enter();
        let obj1 = self.external.c.memory.local::<Object>(1);
        let mut r: Ptr<InObj> = Ptr::null();
        r = self.external.c.inObjList;
        while !r.is_null() {
            if self.external.c.memory.get(r.written()) == 0 {
                self.Object_init(obj1);
                self.external.c.memory.set(r.written(), 1);
                self.XRef_fetch(self.external.c.xref, self.external.c.memory.get(r.ref_().num()), self.external.c.memory.get(r.ref_().gen_()), obj1, 0);
                if self.external.c.memory.get(r.type_()) as i32 == 0 {
                    assert!(self.Object_isStream(obj1) == 0);
                    across(self.pdf_begin_obj(self.external.c.memory.get(r.num()), 2));
                    self.copyFontDict(obj1, r);
                    self.pdf_puts(c!(b"\n"));
                    across(self.pdf_end_obj());
                } else if self.external.c.memory.get(r.type_()) as i32 != 1 {
                    if self.Object_isStream(obj1) != 0 {
                        across(self.pdf_begin_obj(self.external.c.memory.get(r.num()), 0));
                    } else {
                        across(self.pdf_begin_obj(self.external.c.memory.get(r.num()), 2));
                    }
                    self.copyObject(obj1);
                    self.pdf_puts(c!(b"\n"));
                    across(self.pdf_end_obj());
                }
                self.Object_free(obj1);
            }
            r = self.external.c.memory.get(r.next());
        }
        self.external.c.memory.leave(frame);
    }

    fn writeEncodings(&mut self) {
        let frame = self.external.c.memory.enter();
        let glyphNames = self.external.c.memory.local::<Ptr<i8>>(256);
        let mut r: Ptr<UsedEncoding> = Ptr::null();
        let mut n: Ptr<UsedEncoding> = Ptr::null();
        let mut s: Ptr<i8> = Ptr::null();
        let mut i: i32 = 0;
        r = self.external.c.encodingList;
        while !r.is_null() {
            i = 0;
            while i < 256 {
                if self.GfxFont_isCIDFont_virtual(self.external.c.memory.get(r.font())) != 0 {
                    self.pdftex_fail(c!(b"PDF inclusion: CID fonts are not supported (try to disable font replacement to fix this)"), &[]);
                }
                s = self.Gfx8BitFont_getCharName(self.external.c.memory.get(r.font()).cast::<Gfx8BitFont>(), i);
                if !s.is_null() {
                    self.external.c.memory.set(glyphNames.at(i), s);
                } else {
                    self.external.c.memory.set(glyphNames.at(i), self.external.c.notdef);
                }
                i += 1;
            }
            self.epdf_write_enc(glyphNames, self.external.c.memory.get(r.enc_objnum()));
            r = self.external.c.memory.get(r.next());
        }
        r = self.external.c.encodingList;
        while !r.is_null() {
            n = self.external.c.memory.get(r.next());
            self.GfxFont_delete(self.external.c.memory.get(r.font()));
            self.external.c.memory.free(r.cast::<Void>());
            r = n;
        }
        self.external.c.memory.leave(frame);
    }

    fn PdfObject_drop(&mut self, this: Ptr<PdfObject>) {
        self.Object_free(this.iObject());
    }

    fn PDFDoc_delete(&mut self, object: Ptr<PDFDoc>) {
        if !object.is_null() {
            self.PDFDoc_drop(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    fn PDFDoc_isOk(&mut self, this: Ptr<PDFDoc>) -> i32 {
        self.external.c.memory.get(this.ok())
    }

    fn PDFDoc_okToPrint(&mut self, this: Ptr<PDFDoc>, ignoreOwnerPW: i32) -> i32 {
        self.XRef_okToPrint(self.external.c.memory.get(this.xref()), ignoreOwnerPW)
    }

    fn Page_getMediaBox(&mut self, this: Ptr<Page>) -> Ptr<PDFRectangle> {
        self.PageAttrs_getMediaBox(self.external.c.memory.get(this.attrs()))
    }

    fn Page_getCropBox(&mut self, this: Ptr<Page>) -> Ptr<PDFRectangle> {
        self.PageAttrs_getCropBox(self.external.c.memory.get(this.attrs()))
    }

    fn Page_getBleedBox(&mut self, this: Ptr<Page>) -> Ptr<PDFRectangle> {
        self.PageAttrs_getBleedBox(self.external.c.memory.get(this.attrs()))
    }

    fn Page_getTrimBox(&mut self, this: Ptr<Page>) -> Ptr<PDFRectangle> {
        self.PageAttrs_getTrimBox(self.external.c.memory.get(this.attrs()))
    }

    fn Page_getArtBox(&mut self, this: Ptr<Page>) -> Ptr<PDFRectangle> {
        self.PageAttrs_getArtBox(self.external.c.memory.get(this.attrs()))
    }

    fn PageAttrs_getRotate(&mut self, this: Ptr<PageAttrs>) -> i32 {
        self.external.c.memory.get(this.rotate())
    }

    fn PageAttrs_getGroup(&mut self, this: Ptr<PageAttrs>) -> Ptr<Dict> {
        if self.Object_isDict(this.group()) != 0 { self.Object_getDict(this.group()) } else { Ptr::null() }
    }

    pub(crate) fn Object_initNull(&mut self, this: Ptr<Object>) -> Ptr<Object> {
        self.external.c.memory.set(this.type_(), 5);
        this
    }

    pub(crate) fn Object_isInt(&mut self, this: Ptr<Object>) -> i32 {
        i32::from(self.external.c.memory.get(this.type_()) as i32 == 1)
    }

    pub(crate) fn Object_getInt(&mut self, this: Ptr<Object>) -> i32 {
        self.external.c.memory.get(this.either().intg())
    }

    pub(crate) fn Object_isCmd_2(&mut self, this: Ptr<Object>, cmdA: Ptr<i8>) -> i32 {
        i32::from(self.external.c.memory.get(this.type_()) as i32 == 10 && self.external.c.memory.strcmp(self.external.c.memory.get(this.either().cmd()), cmdA) == 0)
    }

    pub(crate) fn Object_isBool(&mut self, this: Ptr<Object>) -> i32 {
        i32::from(self.external.c.memory.get(this.type_()) as i32 == 0)
    }

    pub(crate) fn Object_getBool(&mut self, this: Ptr<Object>) -> i32 {
        self.external.c.memory.get(this.either().booln())
    }

    fn Object_isReal(&mut self, this: Ptr<Object>) -> i32 {
        i32::from(self.external.c.memory.get(this.type_()) as i32 == 2)
    }

    fn Object_getReal(&mut self, this: Ptr<Object>) -> f64 {
        self.external.c.memory.get(this.either().real())
    }

    fn convertNumToPDF(&mut self, mut n: f64) -> Ptr<i8> {
        let frame = self.external.c.memory.enter();
        let ints = self.external.c.memory.local::<i8>(64);
        if n.abs() < self.external.c.convertNumToPDF_epsilon {
            self.external.c.memory.set(self.external.c.convertNumToPDF_buf, b'0' as i8);
            self.external.c.memory.set(self.external.c.convertNumToPDF_buf.at(1), b'\0' as i8);
        } else {
            let mut bindex: i32 = 0;
            let mut sindex: i32 = 0;
            let mut ival: i32 = 0;
            let mut fval: i32 = 0;
            if n < 0.0 {
                let old = bindex;
                bindex += 1;
                self.external.c.memory.set(self.external.c.convertNumToPDF_buf.at(old), b'-' as i8);
                n = -n;
            }
            n += self.external.c.convertNumToPDF_epsilon;
            ival = n.floor() as i32;
            n -= ival as f64;
            self.external.c.memory.sprintf(ints, c!(b"%d"), &[ival.into()]);
            while self.external.c.memory.get(ints.at(sindex)) as i32 != 0 {
                let old_2 = sindex;
                sindex += 1;
                let old_3 = bindex;
                bindex += 1;
                self.external.c.memory.set(self.external.c.convertNumToPDF_buf.at(old_3), self.external.c.memory.get(ints.at(old_2)));
            }
            fval = (n * self.external.c.convertNumToPDF_fact as f64).floor() as i32;
            if fval != 0 {
                let old_4 = bindex;
                bindex += 1;
                self.external.c.memory.set(self.external.c.convertNumToPDF_buf.at(old_4), b'.' as i8);
                sindex = bindex + self.external.c.convertNumToPDF_precision;
                let old_5 = sindex;
                sindex -= 1;
                self.external.c.memory.set(self.external.c.convertNumToPDF_buf.at(old_5), b'\0' as i8);
                while fval % 10 == 0 && sindex >= bindex {
                    let old_6 = sindex;
                    sindex -= 1;
                    self.external.c.memory.set(self.external.c.convertNumToPDF_buf.at(old_6), b'\0' as i8);
                    fval /= 10;
                }
                while sindex >= bindex {
                    let old_7 = sindex;
                    sindex -= 1;
                    self.external.c.memory.set(self.external.c.convertNumToPDF_buf.at(old_7), (fval % 10 + b'0' as i32) as i8);
                    fval /= 10;
                }
            } else {
                let old_8 = bindex;
                bindex += 1;
                self.external.c.memory.set(self.external.c.convertNumToPDF_buf.at(old_8), 0);
            }
        }
        let result = self.external.c.convertNumToPDF_buf;
        self.external.c.memory.leave(frame);
        result
    }

    pub(crate) fn Object_isNum(&mut self, this: Ptr<Object>) -> i32 {
        i32::from(self.external.c.memory.get(this.type_()) as i32 == 1 || self.external.c.memory.get(this.type_()) as i32 == 2)
    }

    pub(crate) fn Object_getNum(&mut self, this: Ptr<Object>) -> f64 {
        if self.external.c.memory.get(this.type_()) as i32 == 1 { self.external.c.memory.get(this.either().intg()) as f64 } else { self.external.c.memory.get(this.either().real()) }
    }

    pub(crate) fn Object_isString(&mut self, this: Ptr<Object>) -> i32 {
        i32::from(self.external.c.memory.get(this.type_()) as i32 == 3)
    }

    pub(crate) fn Object_getString(&mut self, this: Ptr<Object>) -> Ptr<GString> {
        self.external.c.memory.get(this.either().string())
    }

    pub(crate) fn GString_getCString(&mut self, this: Ptr<GString>) -> Ptr<i8> {
        self.external.c.memory.get(this.s())
    }

    pub(crate) fn GString_getLength(&mut self, this: Ptr<GString>) -> i32 {
        self.external.c.memory.get(this.length())
    }

    pub(crate) fn GString_getChar(&mut self, this: Ptr<GString>, i: i32) -> i8 {
        self.external.c.memory.get(self.external.c.memory.get(this.s()).at(i))
    }

    pub(crate) fn Object_isName(&mut self, this: Ptr<Object>) -> i32 {
        i32::from(self.external.c.memory.get(this.type_()) as i32 == 4)
    }

    pub(crate) fn Object_getName(&mut self, this: Ptr<Object>) -> Ptr<i8> {
        self.external.c.memory.get(this.either().name())
    }

    fn copyName(&mut self, mut s: Ptr<i8>) {
        self.pdf_puts(c!(b"/"));
        while self.external.c.memory.get(s) as i32 != 0 {
            if self.external.c.memory.isdigit(self.external.c.memory.get(s) as i32) != 0 || self.external.c.memory.isupper(self.external.c.memory.get(s) as i32) != 0 || self.external.c.memory.islower(self.external.c.memory.get(s) as i32) != 0 || self.external.c.memory.get(s) as i32 == b'_' as i32 || self.external.c.memory.get(s) as i32 == b'.' as i32 || self.external.c.memory.get(s) as i32 == b'-' as i32 || self.external.c.memory.get(s) as i32 == b'+' as i32 {
                loop {
                    loop {
                        if (1 + self.pdf_output.pdf_ptr) as u32 > self.pdf_output.pdf_buf_size as u32 {
                            if i32::from(self.pdf_output.pdf_os_mode) != 0 {
                                across(self.pdf_output.pdf_os_get_os_buf(1));
                            } else if 1 > self.pdf_output.pdf_buf_size as u32 {
                                self.pdftex_fail(c!(b"PDF output buffer overflowed"), &[]);
                            } else {
                                across(self.pdf_flush());
                            }
                        }
                        if !false {
                            break;
                        }
                    }
                    let old = self.pdf_output.pdf_ptr;
                    self.pdf_output.pdf_ptr = old + 1;
                    let index = old;
                    self.pdf_buffer()[index as usize] = self.external.c.memory.get(s) as u8;
                    if !false {
                        break;
                    }
                }
            } else {
                self.pdf_printf(c!(b"#%.2X"), &[(self.external.c.memory.get(s) as i32 & 255).into()]);
            }
            s = s.at(1);
        }
    }

    pub(crate) fn Object_arrayGetNF(&mut self, this: Ptr<Object>, i: i32, obj: Ptr<Object>) -> Ptr<Object> {
        self.Array_getNF(self.external.c.memory.get(this.either().array()), i, obj)
    }

    fn copyDict(&mut self, obj: Ptr<Object>) {
        let mut i: i32 = 0;
        let mut l: i32 = 0;
        if self.Object_isDict(obj) == 0 {
            let value = self.Object_getTypeName(obj);
            self.pdftex_fail(c!(b"PDF inclusion: invalid dict type <%s>"), &[value.into()]);
        }
        i = 0;
        l = self.Object_dictGetLength(obj);
        while i < l {
            self.copyDictEntry(obj, i);
            i += 1;
        }
    }

    pub(crate) fn Dict_getLength(&mut self, this: Ptr<Dict>) -> i32 {
        self.external.c.memory.get(this.length())
    }

    pub(crate) fn Object_dictAdd(&mut self, this: Ptr<Object>, key: Ptr<i8>, val: Ptr<Object>) {
        self.Dict_add(self.external.c.memory.get(this.either().dict()), key, val);
    }

    fn PageAttrs_getResourceDict(&mut self, this: Ptr<PageAttrs>) -> Ptr<Dict> {
        if self.Object_isDict(this.resources()) != 0 { self.Object_getDict(this.resources()) } else { Ptr::null() }
    }

    fn Object_dictGetValNF(&mut self, this: Ptr<Object>, i: i32, obj: Ptr<Object>) -> Ptr<Object> {
        self.Dict_getValNF(self.external.c.memory.get(this.either().dict()), i, obj)
    }

    fn copyFont(&mut self, tag: Ptr<i8>, fontRef: Ptr<Object>) {
        let frame = self.external.c.memory.enter();
        let temporary = self.external.c.memory.local::<Ref>(1);
        let temporary_2 = self.external.c.memory.local::<Ref>(1);
        let temporary_3 = self.external.c.memory.local::<Ref>(1);
        let fontdict = self.external.c.memory.local::<PdfObject>(1);
        let subtype = self.external.c.memory.local::<PdfObject>(1);
        let basefont = self.external.c.memory.local::<PdfObject>(1);
        let fontdescRef = self.external.c.memory.local::<PdfObject>(1);
        let fontdesc = self.external.c.memory.local::<PdfObject>(1);
        let charset = self.external.c.memory.local::<PdfObject>(1);
        let fontfile = self.external.c.memory.local::<PdfObject>(1);
        let ffsubtype = self.external.c.memory.local::<PdfObject>(1);
        let stemV = self.external.c.memory.local::<PdfObject>(1);
        let ref_ = self.external.c.memory.local::<Ref>(1);
        self.PdfObject_init(fontdict);
        self.PdfObject_init(subtype);
        self.PdfObject_init(basefont);
        self.PdfObject_init(fontdescRef);
        self.PdfObject_init(fontdesc);
        self.PdfObject_init(charset);
        self.PdfObject_init(fontfile);
        self.PdfObject_init(ffsubtype);
        self.PdfObject_init(stemV);
        let mut gfont: Ptr<GfxFont> = Ptr::null();
        let mut fd: Ptr<FdEntry> = Ptr::null();
        let mut fontmap: Ptr<FmEntry> = Ptr::null();
        let mut p: Ptr<InObj> = Ptr::null();
        self.Object_getRef(fontRef, ref_);
        p = self.external.c.inObjList;
        while !p.is_null() {
            if self.external.c.memory.get(p.ref_().num()) == self.external.c.memory.get(ref_.num()) && self.external.c.memory.get(p.ref_().gen_()) == self.external.c.memory.get(ref_.gen_()) {
                self.copyName(tag);
                self.pdf_printf(c!(b" %d 0 R "), &[self.external.c.memory.get(p.num()).into()]);
                {
                    self.PdfObject_drop(stemV);
                    self.PdfObject_drop(ffsubtype);
                    self.PdfObject_drop(fontfile);
                    self.PdfObject_drop(charset);
                    self.PdfObject_drop(fontdesc);
                    self.PdfObject_drop(fontdescRef);
                    self.PdfObject_drop(basefont);
                    self.PdfObject_drop(subtype);
                    self.PdfObject_drop(fontdict);
                    self.external.c.memory.leave(frame);
                    return;
                }
            }
            p = self.external.c.memory.get(p.next());
        }
        if self.pdf_page.fixed_inclusion_copy_font == 0 && {
            let value = self.PdfObject_address(fontdict);
            let value_2 = self.Object_fetch(fontRef, self.external.c.xref, value, 0);
            self.Object_isDict(value_2) != 0
        } && {
            let value_3 = self.PdfObject_arrow(fontdict);
            let value_4 = self.PdfObject_address(subtype);
            let value_5 = self.Object_dictLookup(value_3, c!(b"Subtype"), value_4, 0);
            self.Object_isName(value_5) != 0
        } && {
            let value_6 = self.PdfObject_arrow(subtype);
            let value_7 = self.Object_getName(value_6);
            self.external.c.memory.strcmp(value_7, c!(b"Type1")) == 0
        } && {
            let value_8 = self.PdfObject_arrow(fontdict);
            let value_9 = self.PdfObject_address(basefont);
            let value_10 = self.Object_dictLookup(value_8, c!(b"BaseFont"), value_9, 0);
            self.Object_isName(value_10) != 0
        } && {
            let value_11 = self.PdfObject_arrow(fontdict);
            let value_12 = self.PdfObject_address(fontdescRef);
            let value_13 = self.Object_dictLookupNF(value_11, c!(b"FontDescriptor"), value_12);
            self.Object_isRef(value_13) != 0
        } && {
            let value_14 = self.PdfObject_arrow(fontdescRef);
            let value_15 = self.PdfObject_address(fontdesc);
            let value_16 = self.Object_fetch(value_14, self.external.c.xref, value_15, 0);
            self.Object_isDict(value_16) != 0
        } && {
            let value_17 = self.PdfObject_arrow(fontdesc);
            let value_18 = self.PdfObject_address(fontfile);
            let value_19 = self.Object_dictLookup(value_17, c!(b"FontFile"), value_18, 0);
            self.Object_isStream(value_19) != 0 || true && {
                let value_20 = self.PdfObject_arrow(fontdesc);
                let value_21 = self.PdfObject_address(fontfile);
                let value_22 = self.Object_dictLookup(value_20, c!(b"FontFile3"), value_21, 0);
                self.Object_isStream(value_22) != 0
            } && {
                let value_23 = self.PdfObject_arrow(fontfile);
                let value_24 = self.Object_streamGetDict(value_23);
                let value_25 = self.PdfObject_address(ffsubtype);
                let value_26 = self.Dict_lookup(value_24, c!(b"Subtype"), value_25, 0);
                self.Object_isName(value_26) != 0
            } && {
                let value_27 = self.PdfObject_arrow(ffsubtype);
                let value_28 = self.Object_getName(value_27);
                self.external.c.memory.strcmp(value_28, c!(b"Type1C")) == 0
            }
        } && {
            let value_29 = self.PdfObject_arrow(basefont);
            let value_30 = self.Object_getName(value_29);
            fontmap = self.lookup_fontmap(value_30);
            !fontmap.is_null()
        } {
            let value_31 = self.PdfObject_arrow(fontdesc);
            let value_32 = self.PdfObject_address(stemV);
            self.Object_dictLookup(value_31, c!(b"StemV"), value_32, 0);
            let value_33 = self.PdfObject_arrow(stemV);
            let value_34 = self.Object_getNum(value_33);
            let value_35 = self.round(value_34);
            fd = self.epdf_create_fontdescriptor(fontmap, value_35);
            let value_36 = self.PdfObject_arrow(fontdesc);
            let value_37 = self.PdfObject_address(charset);
            if !self.Object_dictLookup(value_36, c!(b"CharSet"), value_37, 0).is_null() && {
                let value_38 = self.PdfObject_arrow(charset);
                self.Object_isString(value_38) != 0
            } && self.is_subsetable(fontmap) != 0 {
                let value_39 = self.PdfObject_arrow(charset);
                let value_40 = self.Object_getString(value_39);
                let value_41 = self.GString_getCString(value_40);
                self.epdf_mark_glyphs(fd, value_41);
            } else {
                self.embed_whole_font(fd);
            }
            let value_42 = self.PdfObject_arrow(fontdescRef);
            self.Object_getRef(value_42, temporary);
            self.addInObj(1, temporary, fd, 0);
            self.copyName(tag);
            self.Object_getRef(fontRef, temporary_2);
            let value_43 = self.PdfObject_arrow(fontdict);
            let value_44 = self.Object_getDict(value_43);
            gfont = self.GfxFont_makeFont(self.external.c.xref, tag, temporary_2, value_44);
            self.Object_getRef(fontRef, temporary_3);
            let value_45 = self.addEncoding(gfont);
            let value_46 = self.addInObj(0, temporary_3, fd, value_45);
            self.pdf_printf(c!(b" %d 0 R "), &[value_46.into()]);
        } else {
            self.copyName(tag);
            self.pdf_puts(c!(b" "));
            self.copyObject(fontRef);
        }
        self.PdfObject_drop(stemV);
        self.PdfObject_drop(ffsubtype);
        self.PdfObject_drop(fontfile);
        self.PdfObject_drop(charset);
        self.PdfObject_drop(fontdesc);
        self.PdfObject_drop(fontdescRef);
        self.PdfObject_drop(basefont);
        self.PdfObject_drop(subtype);
        self.PdfObject_drop(fontdict);
        self.external.c.memory.leave(frame);
    }

    pub(crate) fn Array_getLength(&mut self, this: Ptr<Array>) -> i32 {
        self.external.c.memory.get(this.length())
    }

    pub(crate) fn GString_delete(&mut self, object: Ptr<GString>) {
        if !object.is_null() {
            self.GString_drop(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    pub(crate) fn Array_decRef(&mut self, this: Ptr<Array>) -> i64 {
        self.external.c.memory.set(this.ref_(), self.external.c.memory.get(this.ref_()) - 1);
        self.external.c.memory.get(this.ref_())
    }

    pub(crate) fn Array_delete(&mut self, object: Ptr<Array>) {
        if !object.is_null() {
            self.Array_drop(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    pub(crate) fn Dict_decRef(&mut self, this: Ptr<Dict>) -> i64 {
        self.external.c.memory.set(this.ref_(), self.external.c.memory.get(this.ref_()) - 1);
        self.external.c.memory.get(this.ref_())
    }

    pub(crate) fn Dict_delete(&mut self, object: Ptr<Dict>) {
        if !object.is_null() {
            self.Dict_drop(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    pub(crate) fn Stream_delete(&mut self, object: Ptr<Stream>) {
        if !object.is_null() {
            self.Stream_drop_virtual(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    fn copyFontDict(&mut self, obj: Ptr<Object>, r: Ptr<InObj>) {
        let mut i: i32 = 0;
        let mut l: i32 = 0;
        let mut key: Ptr<i8> = Ptr::null();
        if self.Object_isDict(obj) == 0 {
            let value = self.Object_getTypeName(obj);
            self.pdftex_fail(c!(b"PDF inclusion: invalid dict type <%s>"), &[value.into()]);
        }
        self.pdf_puts(c!(b"<<\n"));
        assert!(self.external.c.memory.get(r.type_()) as i32 == 0);
        i = 0;
        l = self.Object_dictGetLength(obj);
        while i < l {
            'step: {
                key = self.Object_dictGetKey(obj, i);
                let value_2 = self.external.c.memory.strlen(c!(b"FontDescriptor"));
                if self.external.c.memory.strncmp(c!(b"FontDescriptor"), key, value_2) == 0 || {
                    let value_3 = self.external.c.memory.strlen(c!(b"BaseFont"));
                    self.external.c.memory.strncmp(c!(b"BaseFont"), key, value_3) == 0
                } || {
                    let value_4 = self.external.c.memory.strlen(c!(b"Encoding"));
                    self.external.c.memory.strncmp(c!(b"Encoding"), key, value_4) == 0
                } {
                    break 'step;
                }
                self.copyDictEntry(obj, i);
            }
            i += 1;
        }
        let value_5 = self.get_fd_objnum(self.external.c.memory.get(r.fd()));
        self.pdf_printf(c!(b"/FontDescriptor %d 0 R\n"), &[value_5.into()]);
        let value_6 = self.get_fn_objnum(self.external.c.memory.get(r.fd()));
        self.pdf_printf(c!(b"/BaseFont %d 0 R\n"), &[value_6.into()]);
        self.pdf_printf(c!(b"/Encoding %d 0 R\n"), &[self.external.c.memory.get(r.enc_objnum()).into()]);
        self.pdf_puts(c!(b">>"));
    }

    fn Gfx8BitFont_getCharName(&mut self, this: Ptr<Gfx8BitFont>, code: i32) -> Ptr<i8> {
        self.external.c.memory.get(this.enc().at(code))
    }

    fn GfxFont_delete(&mut self, object: Ptr<GfxFont>) {
        if !object.is_null() {
            self.GfxFont_drop_virtual(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    pub(crate) fn PSFontParam16_delete(&mut self, object: Ptr<PSFontParam16>) {
        if !object.is_null() {
            self.PSFontParam16_drop(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    pub(crate) fn KeyBinding_delete(&mut self, object: Ptr<KeyBinding>) {
        if !object.is_null() {
            self.KeyBinding_drop(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    pub(crate) fn PopupMenuCmd_delete(&mut self, object: Ptr<PopupMenuCmd>) {
        if !object.is_null() {
            self.PopupMenuCmd_drop(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    pub(crate) fn Object_dictLookup(&mut self, this: Ptr<Object>, key: Ptr<i8>, obj: Ptr<Object>, recursion: i32) -> Ptr<Object> {
        self.Dict_lookup(self.external.c.memory.get(this.either().dict()), key, obj, recursion)
    }

    pub(crate) fn Object_getArray(&mut self, this: Ptr<Object>) -> Ptr<Array> {
        self.external.c.memory.get(this.either().array())
    }

    fn PageAttrs_getMediaBox(&mut self, this: Ptr<PageAttrs>) -> Ptr<PDFRectangle> {
        this.mediaBox()
    }

    fn PageAttrs_getCropBox(&mut self, this: Ptr<PageAttrs>) -> Ptr<PDFRectangle> {
        this.cropBox()
    }

    fn PageAttrs_getBleedBox(&mut self, this: Ptr<PageAttrs>) -> Ptr<PDFRectangle> {
        this.bleedBox()
    }

    fn PageAttrs_getTrimBox(&mut self, this: Ptr<PageAttrs>) -> Ptr<PDFRectangle> {
        this.trimBox()
    }

    fn PageAttrs_getArtBox(&mut self, this: Ptr<PageAttrs>) -> Ptr<PDFRectangle> {
        this.artBox()
    }

    pub(crate) fn GString_copy(&mut self, this: Ptr<GString>) -> Ptr<GString> {
        self.GString_new_5(this)
    }

    pub(crate) fn Array_incRef(&mut self, this: Ptr<Array>) -> i64 {
        self.external.c.memory.set(this.ref_(), self.external.c.memory.get(this.ref_()) + 1);
        self.external.c.memory.get(this.ref_())
    }

    pub(crate) fn Dict_incRef(&mut self, this: Ptr<Dict>) -> i64 {
        self.external.c.memory.set(this.ref_(), self.external.c.memory.get(this.ref_()) + 1);
        self.external.c.memory.get(this.ref_())
    }

    pub(crate) fn Object_isEOF(&mut self, this: Ptr<Object>) -> i32 {
        i32::from(self.external.c.memory.get(this.type_()) as i32 == 12)
    }

    pub(crate) fn Object_arrayAdd(&mut self, this: Ptr<Object>, elem: Ptr<Object>) {
        self.Array_add(self.external.c.memory.get(this.either().array()), elem);
    }

    pub(crate) fn Object_isError(&mut self, this: Ptr<Object>) -> i32 {
        i32::from(self.external.c.memory.get(this.type_()) as i32 == 11)
    }

    pub(crate) fn Object_initError(&mut self, this: Ptr<Object>) -> Ptr<Object> {
        self.external.c.memory.set(this.type_(), 11);
        this
    }

    pub(crate) fn Object_initRef(&mut self, this: Ptr<Object>, numA: i32, genA: i32) -> Ptr<Object> {
        self.external.c.memory.set(this.type_(), 9);
        self.external.c.memory.set(this.either().ref_().num(), numA);
        self.external.c.memory.set(this.either().ref_().gen_(), genA);
        this
    }

    pub(crate) fn Object_initInt(&mut self, this: Ptr<Object>, intgA: i32) -> Ptr<Object> {
        self.external.c.memory.set(this.type_(), 1);
        self.external.c.memory.set(this.either().intg(), intgA);
        this
    }

    fn FilterStream_getDict(&mut self, this: Ptr<FilterStream>) -> Ptr<Dict> {
        self.Stream_getDict_virtual(self.external.c.memory.get(this.str()))
    }

    fn BaseStream_getUndecodedStream(&mut self, this: Ptr<BaseStream>) -> Ptr<Stream> {
        this.cast::<Stream>()
    }

    fn BaseStream_getDict(&mut self, this: Ptr<BaseStream>) -> Ptr<Dict> {
        self.Object_getDict(this.dict())
    }

    fn MemStream_getChar(&mut self, this: Ptr<MemStream>) -> i32 {
        return if self.external.c.memory.get(this.bufPtr()) < self.external.c.memory.get(this.bufEnd()) {
            let old = self.external.c.memory.get(this.bufPtr());
            self.external.c.memory.set(this.bufPtr(), old.at(1));
            self.external.c.memory.get(old) as i32 & 255
        } else { -1 };
    }

    pub(crate) fn Object_initString(&mut self, this: Ptr<Object>, stringA: Ptr<GString>) -> Ptr<Object> {
        self.external.c.memory.set(this.type_(), 3);
        self.external.c.memory.set(this.either().string(), stringA);
        this
    }

    pub(crate) fn Object_dictLookupNF(&mut self, this: Ptr<Object>, key: Ptr<i8>, obj: Ptr<Object>) -> Ptr<Object> {
        self.Dict_lookupNF(self.external.c.memory.get(this.either().dict()), key, obj)
    }

    fn copyDictEntry(&mut self, obj: Ptr<Object>, i: i32) {
        let frame = self.external.c.memory.enter();
        let obj1 = self.external.c.memory.local::<PdfObject>(1);
        self.PdfObject_init(obj1);
        let value = self.Object_dictGetKey(obj, i);
        self.copyName(value);
        self.pdf_puts(c!(b" "));
        let value_2 = self.PdfObject_address(obj1);
        self.Object_dictGetValNF(obj, i, value_2);
        let value_3 = self.PdfObject_address(obj1);
        self.copyObject(value_3);
        self.pdf_puts(c!(b"\n"));
        self.PdfObject_drop(obj1);
        self.external.c.memory.leave(frame);
    }

    fn addEncoding(&mut self, gfont: Ptr<GfxFont>) -> i32 {
        let mut n: Ptr<UsedEncoding> = Ptr::null();
        n = self.external.c.memory.malloc(24).cast::<UsedEncoding>();
        self.external.c.memory.set(n.next(), self.external.c.encodingList);
        self.external.c.encodingList = n;
        self.external.c.memory.set(n.font(), gfont);
        let value = across(self.pdf_new_objnum());
        self.external.c.memory.set(n.enc_objnum(), value);
        self.external.c.memory.get(n.enc_objnum())
    }

    pub(crate) fn Catalog_delete(&mut self, object: Ptr<Catalog>) {
        if !object.is_null() {
            self.Catalog_drop(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    pub(crate) fn XRef_delete(&mut self, object: Ptr<XRef>) {
        if !object.is_null() {
            self.XRef_drop(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    pub(crate) fn BaseStream_delete(&mut self, object: Ptr<BaseStream>) {
        if !object.is_null() {
            self.Stream_drop_virtual(object.cast::<Stream>());
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    fn FileStream_getChar(&mut self, this: Ptr<FileStream>) -> i32 {
        return if self.external.c.memory.get(this.bufPtr()) >= self.external.c.memory.get(this.bufEnd()) && self.FileStream_fillBuf(this) == 0 { -1 } else {
            let old = self.external.c.memory.get(this.bufPtr());
            self.external.c.memory.set(this.bufPtr(), old.at(1));
            self.external.c.memory.get(old) as i32 & 255
        };
    }

    pub(crate) fn Page_isOk(&mut self, this: Ptr<Page>) -> i32 {
        self.external.c.memory.get(this.ok())
    }

    pub(crate) fn Page_delete(&mut self, object: Ptr<Page>) {
        if !object.is_null() {
            self.Page_drop(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    pub(crate) fn Object_streamReset(&mut self, this: Ptr<Object>) {
        self.Stream_reset_virtual(self.external.c.memory.get(this.either().stream()));
    }

    pub(crate) fn Object_initEOF(&mut self, this: Ptr<Object>) -> Ptr<Object> {
        self.external.c.memory.set(this.type_(), 12);
        this
    }

    pub(crate) fn Object_initReal(&mut self, this: Ptr<Object>, realA: f64) -> Ptr<Object> {
        self.external.c.memory.set(this.type_(), 2);
        self.external.c.memory.set(this.either().real(), realA);
        this
    }

    pub(crate) fn Object_initName(&mut self, this: Ptr<Object>, nameA: Ptr<i8>) -> Ptr<Object> {
        self.external.c.memory.set(this.type_(), 4);
        let value = self.copyString(nameA);
        self.external.c.memory.set(this.either().name(), value);
        this
    }

    pub(crate) fn Object_initCmd(&mut self, this: Ptr<Object>, cmdA: Ptr<i8>) -> Ptr<Object> {
        self.external.c.memory.set(this.type_(), 10);
        let value = self.copyString(cmdA);
        self.external.c.memory.set(this.either().cmd(), value);
        this
    }

    pub(crate) fn Object_initBool(&mut self, this: Ptr<Object>, boolnA: i32) -> Ptr<Object> {
        self.external.c.memory.set(this.type_(), 0);
        self.external.c.memory.set(this.either().booln(), boolnA);
        this
    }

    fn FilterStream_getPos(&mut self, this: Ptr<FilterStream>) -> i64 {
        self.Stream_getPos_virtual(self.external.c.memory.get(this.str()))
    }

    fn MemStream_getPos(&mut self, this: Ptr<MemStream>) -> i64 {
        self.external.c.memory.get(this.bufPtr()).since(self.external.c.memory.get(this.buf()))
    }

    fn FileStream_getPos(&mut self, this: Ptr<FileStream>) -> i64 {
        self.external.c.memory.get(this.bufPos()) + self.external.c.memory.get(this.bufPtr()).since(this.buf()) as i32 as i64
    }

    fn FilterStream_getBaseStream(&mut self, this: Ptr<FilterStream>) -> Ptr<BaseStream> {
        self.Stream_getBaseStream_virtual(self.external.c.memory.get(this.str()))
    }

    fn BaseStream_getBaseStream(&mut self, this: Ptr<BaseStream>) -> Ptr<BaseStream> {
        this
    }

    pub(crate) fn Object_isName_2(&mut self, this: Ptr<Object>, nameA: Ptr<i8>) -> i32 {
        i32::from(self.external.c.memory.get(this.type_()) as i32 == 4 && self.external.c.memory.strcmp(self.external.c.memory.get(this.either().name()), nameA) == 0)
    }

    fn MemStream_lookChar(&mut self, this: Ptr<MemStream>) -> i32 {
        if self.external.c.memory.get(this.bufPtr()) < self.external.c.memory.get(this.bufEnd()) { self.external.c.memory.get(self.external.c.memory.get(this.bufPtr())) as i32 & 255 } else { -1 }
    }

    fn FileStream_lookChar(&mut self, this: Ptr<FileStream>) -> i32 {
        if self.external.c.memory.get(this.bufPtr()) >= self.external.c.memory.get(this.bufEnd()) && self.FileStream_fillBuf(this) == 0 { -1 } else { self.external.c.memory.get(self.external.c.memory.get(this.bufPtr())) as i32 & 255 }
    }

    fn GfxFont_isCIDFont(&mut self, this: Ptr<GfxFont>) -> i32 {
        0
    }

    fn GfxCIDFont_isCIDFont(&mut self, this: Ptr<GfxCIDFont>) -> i32 {
        1
    }

    pub(crate) fn Catalog_getOutline(&mut self, this: Ptr<Catalog>) -> Ptr<Object> {
        this.outline()
    }

    pub(crate) fn Object_getRefNum(&mut self, this: Ptr<Object>) -> i32 {
        self.external.c.memory.get(this.either().ref_().num())
    }

    pub(crate) fn Object_getRefGen(&mut self, this: Ptr<Object>) -> i32 {
        self.external.c.memory.get(this.either().ref_().gen_())
    }

    pub(crate) fn Object_isNone(&mut self, this: Ptr<Object>) -> i32 {
        i32::from(self.external.c.memory.get(this.type_()) as i32 == 13)
    }

    pub(crate) fn Object_streamGetChar(&mut self, this: Ptr<Object>) -> i32 {
        self.Stream_getChar_virtual(self.external.c.memory.get(this.either().stream()))
    }

    pub(crate) fn Object_streamClose(&mut self, this: Ptr<Object>) {
        self.Stream_close_virtual(self.external.c.memory.get(this.either().stream()));
    }

    pub(crate) fn Object_streamLookChar(&mut self, this: Ptr<Object>) -> i32 {
        self.Stream_lookChar_virtual(self.external.c.memory.get(this.either().stream()))
    }

    pub(crate) fn Object_streamGetPos(&mut self, this: Ptr<Object>) -> i64 {
        self.Stream_getPos_virtual(self.external.c.memory.get(this.either().stream()))
    }

    pub(crate) fn Object_streamSetPos(&mut self, this: Ptr<Object>, pos: i64, dir: i32) {
        self.Stream_setPos_virtual(self.external.c.memory.get(this.either().stream()), pos, dir);
    }

    fn FilterStream_getUndecodedStream(&mut self, this: Ptr<FilterStream>) -> Ptr<Stream> {
        self.Stream_getUndecodedStream_virtual(self.external.c.memory.get(this.str()))
    }

    fn EOFStream_reset(&mut self, this: Ptr<EOFStream>) {

    }

    fn EOFStream_getChar(&mut self, this: Ptr<EOFStream>) -> i32 {
        -1
    }

    fn EOFStream_getBlock(&mut self, this: Ptr<EOFStream>, blk: Ptr<i8>, size: i32) -> i32 {
        0
    }

    fn EOFStream_lookChar(&mut self, this: Ptr<EOFStream>) -> i32 {
        -1
    }

    pub(crate) fn XRef_isOk(&mut self, this: Ptr<XRef>) -> i32 {
        self.external.c.memory.get(this.ok())
    }

    pub(crate) fn XRef_getErrorCode(&mut self, this: Ptr<XRef>) -> i32 {
        self.external.c.memory.get(this.errCode())
    }

    pub(crate) fn Catalog_isOk(&mut self, this: Ptr<Catalog>) -> i32 {
        self.external.c.memory.get(this.ok())
    }

    pub(crate) fn PDFRectangle_init(&mut self, this: Ptr<PDFRectangle>) {
        let value = 0.0;
        self.external.c.memory.set(this.y2(), value);
        let value_2 = value;
        self.external.c.memory.set(this.x2(), value_2);
        let value_3 = value_2;
        self.external.c.memory.set(this.y1(), value_3);
        self.external.c.memory.set(this.x1(), value_3);
    }

    pub(crate) fn PageAttrs_delete(&mut self, object: Ptr<PageAttrs>) {
        if !object.is_null() {
            self.PageAttrs_drop(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    fn ASCIIHexStream_getChar(&mut self, this: Ptr<ASCIIHexStream>) -> i32 {
        let c: i32 = self.Stream_lookChar_virtual(this.cast::<Stream>());
        self.external.c.memory.set(this.buf(), -1);
        c
    }

    fn ASCII85Stream_getChar(&mut self, this: Ptr<ASCII85Stream>) -> i32 {
        let ch: i32 = self.Stream_lookChar_virtual(this.cast::<Stream>());
        self.external.c.memory.set(this.index(), self.external.c.memory.get(this.index()) + 1);
        ch
    }

    fn RunLengthStream_getChar(&mut self, this: Ptr<RunLengthStream>) -> i32 {
        return if self.external.c.memory.get(this.bufPtr()) >= self.external.c.memory.get(this.bufEnd()) && self.RunLengthStream_fillBuf(this) == 0 { -1 } else {
            let old = self.external.c.memory.get(this.bufPtr());
            self.external.c.memory.set(this.bufPtr(), old.at(1));
            self.external.c.memory.get(old) as i32 & 255
        };
    }

    fn RunLengthStream_lookChar(&mut self, this: Ptr<RunLengthStream>) -> i32 {
        if self.external.c.memory.get(this.bufPtr()) >= self.external.c.memory.get(this.bufEnd()) && self.RunLengthStream_fillBuf(this) == 0 { -1 } else { self.external.c.memory.get(self.external.c.memory.get(this.bufPtr())) as i32 & 255 }
    }

    fn EmbedStream_reset(&mut self, this: Ptr<EmbedStream>) {

    }

    fn EmbedStream_getPos(&mut self, this: Ptr<EmbedStream>) -> i64 {
        self.Stream_getPos_virtual(self.external.c.memory.get(this.str()))
    }

    pub(crate) fn GfxFont_isFixedWidth(&mut self, this: Ptr<GfxFont>) -> i32 {
        self.external.c.memory.get(this.flags()) & 1
    }

    pub(crate) fn GfxFont_isSerif(&mut self, this: Ptr<GfxFont>) -> i32 {
        self.external.c.memory.get(this.flags()) & 2
    }

    pub(crate) fn GfxFont_isBold(&mut self, this: Ptr<GfxFont>) -> i32 {
        self.external.c.memory.get(this.flags()) & 262144
    }

    pub(crate) fn GfxFont_isItalic(&mut self, this: Ptr<GfxFont>) -> i32 {
        self.external.c.memory.get(this.flags()) & 64
    }

    pub(crate) fn XRef_getTrailerDict(&mut self, this: Ptr<XRef>) -> Ptr<Object> {
        this.trailerDict()
    }

    pub(crate) fn Catalog_getOCProperties(&mut self, this: Ptr<Catalog>) -> Ptr<Object> {
        this.ocProperties()
    }

    pub(crate) fn StreamPredictor_getPredictor(&mut self, this: Ptr<StreamPredictor>) -> i32 {
        self.external.c.memory.get(this.predictor())
    }

    pub(crate) fn StreamPredictor_getWidth(&mut self, this: Ptr<StreamPredictor>) -> i32 {
        self.external.c.memory.get(this.width())
    }

    pub(crate) fn StreamPredictor_getNComps(&mut self, this: Ptr<StreamPredictor>) -> i32 {
        self.external.c.memory.get(this.nComps())
    }

    pub(crate) fn StreamPredictor_getNBits(&mut self, this: Ptr<StreamPredictor>) -> i32 {
        self.external.c.memory.get(this.nBits())
    }

    pub(crate) fn StreamPredictor_delete(&mut self, object: Ptr<StreamPredictor>) {
        if !object.is_null() {
            self.StreamPredictor_drop(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    pub(crate) fn CCITTFaxStream_eatBits(&mut self, this: Ptr<CCITTFaxStream>, n: i32) {
        let value = self.external.c.memory.get(this.inputBits()) - n;
        self.external.c.memory.set(this.inputBits(), value);
        if value < 0 {
            self.external.c.memory.set(this.inputBits(), 0);
        }
    }

    pub(crate) fn BufStream_delete(&mut self, object: Ptr<BufStream>) {
        if !object.is_null() {
            self.Stream_drop_virtual(object.cast::<Stream>());
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    pub(crate) fn Object_streamGetBlock(&mut self, this: Ptr<Object>, blk: Ptr<i8>, size: i32) -> i32 {
        self.Stream_getBlock_virtual(self.external.c.memory.get(this.either().stream()), blk, size)
    }

    pub(crate) fn LinkAction_delete(&mut self, object: Ptr<LinkAction>) {
        if !object.is_null() {
            self.LinkAction_drop_virtual(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    fn MemStream_getStart(&mut self, this: Ptr<MemStream>) -> i64 {
        self.external.c.memory.get(this.start()) as i64
    }

    fn FileStream_getStart(&mut self, this: Ptr<FileStream>) -> i64 {
        self.external.c.memory.get(this.start())
    }

    pub(crate) fn Dict_setXRef(&mut self, this: Ptr<Dict>, xrefA: Ptr<XRef>) {
        self.external.c.memory.set(this.xref(), xrefA);
    }

    pub(crate) fn XRef_getCatalog(&mut self, this: Ptr<XRef>, obj: Ptr<Object>) -> Ptr<Object> {
        self.XRef_fetch(this, self.external.c.memory.get(this.rootNum()), self.external.c.memory.get(this.rootGen()), obj, 0)
    }

    pub(crate) fn PDFDoc_getFileName(&mut self, this: Ptr<PDFDoc>) -> Ptr<GString> {
        self.external.c.memory.get(this.fileName())
    }

    pub(crate) fn StreamPredictor_isOk(&mut self, this: Ptr<StreamPredictor>) -> i32 {
        self.external.c.memory.get(this.ok())
    }

    pub(crate) fn PDFDoc_getCore(&mut self, this: Ptr<PDFDoc>) -> Ptr<PDFCore> {
        self.external.c.memory.get(this.core())
    }

    pub(crate) fn Catalog_getNeedsRendering(&mut self, this: Ptr<Catalog>) -> i32 {
        self.external.c.memory.get(this.needsRendering())
    }

    pub(crate) fn Page_getAnnots(&mut self, this: Ptr<Page>, obj: Ptr<Object>) -> Ptr<Object> {
        self.Object_fetch(this.annots(), self.external.c.memory.get(this.xref()), obj, 0)
    }

    pub(crate) fn XRef_getNumObjects(&mut self, this: Ptr<XRef>) -> i32 {
        self.external.c.memory.get(this.last()) + 1
    }

    fn LinkGoTo_isOk(&mut self, this: Ptr<LinkGoTo>) -> i32 {
        i32::from(!self.external.c.memory.get(this.dest()).is_null() || !self.external.c.memory.get(this.namedDest()).is_null())
    }

    fn LinkGoToR_isOk(&mut self, this: Ptr<LinkGoToR>) -> i32 {
        i32::from(!self.external.c.memory.get(this.fileName()).is_null() && (!self.external.c.memory.get(this.dest()).is_null() || !self.external.c.memory.get(this.namedDest()).is_null()))
    }

    fn LinkLaunch_isOk(&mut self, this: Ptr<LinkLaunch>) -> i32 {
        i32::from(!self.external.c.memory.get(this.fileName()).is_null())
    }

    fn LinkURI_isOk(&mut self, this: Ptr<LinkURI>) -> i32 {
        i32::from(!self.external.c.memory.get(this.uri()).is_null())
    }

    fn LinkNamed_isOk(&mut self, this: Ptr<LinkNamed>) -> i32 {
        i32::from(!self.external.c.memory.get(this.name()).is_null())
    }

    fn LinkMovie_isOk(&mut self, this: Ptr<LinkMovie>) -> i32 {
        i32::from(self.external.c.memory.get(this.annotRef().num()) >= 0 || !self.external.c.memory.get(this.title()).is_null())
    }

    fn LinkJavaScript_isOk(&mut self, this: Ptr<LinkJavaScript>) -> i32 {
        i32::from(!self.external.c.memory.get(this.js()).is_null())
    }

    fn LinkSubmitForm_isOk(&mut self, this: Ptr<LinkSubmitForm>) -> i32 {
        i32::from(!self.external.c.memory.get(this.url()).is_null())
    }

    fn LinkHide_isOk(&mut self, this: Ptr<LinkHide>) -> i32 {
        i32::from(self.Object_isNull(this.fields()) == 0)
    }

    fn LinkUnknown_isOk(&mut self, this: Ptr<LinkUnknown>) -> i32 {
        i32::from(!self.external.c.memory.get(this.action()).is_null())
    }

    pub(crate) fn LinkAction_drop(&mut self, this: Ptr<LinkAction>) {
        self.external.c.memory.set(this.class(), 21);
    }

    fn Stream_getUndecodedStream_virtual(&mut self, this: Ptr<Stream>) -> Ptr<Stream> {
        match self.external.c.memory.get(this.class()) {
            87 => {
                return self.DecryptStream_getUndecodedStream(this.cast::<DecryptStream>());
            }
            2 | 4 | 5 | 6 => {
                return self.BaseStream_getUndecodedStream(this.cast::<BaseStream>());
            }
            3 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 90 | 94 => {
                return self.FilterStream_getUndecodedStream(this.cast::<FilterStream>());
            }
            _ => {}
        }
        unreachable!("C gives this no value")
    }

    pub(crate) fn BaseStream_makeSubStream_virtual(&mut self, this: Ptr<BaseStream>, a1: i64, a2: i32, a3: i64, a4: Ptr<Object>) -> Ptr<Stream> {
        match self.external.c.memory.get(this.cast::<Stream>().class()) {
            5 => {
                return self.MemStream_makeSubStream(this.cast::<MemStream>(), a1, a2, a3, a4);
            }
            4 => {
                return self.FileStream_makeSubStream(this.cast::<FileStream>(), a1, a2, a3, a4);
            }
            6 => {
                return self.EmbedStream_makeSubStream(this.cast::<EmbedStream>(), a1, a2, a3, a4);
            }
            _ => {}
        }
        unreachable!("C gives this no value")
    }

    pub(crate) fn Stream_getDict_virtual(&mut self, this: Ptr<Stream>) -> Ptr<Dict> {
        match self.external.c.memory.get(this.class()) {
            3 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 87 | 90 | 94 => {
                return self.FilterStream_getDict(this.cast::<FilterStream>());
            }
            2 | 4 | 5 | 6 => {
                return self.BaseStream_getDict(this.cast::<BaseStream>());
            }
            _ => {}
        }
        unreachable!("C gives this no value")
    }

    pub(crate) fn Stream_reset_virtual(&mut self, this: Ptr<Stream>) {
        match self.external.c.memory.get(this.class()) {
            87 => {
                self.DecryptStream_reset(this.cast::<DecryptStream>());
            }
            5 => {
                self.MemStream_reset(this.cast::<MemStream>());
            }
            4 => {
                self.FileStream_reset(this.cast::<FileStream>());
            }
            14 => {
                self.EOFStream_reset(this.cast::<EOFStream>());
            }
            7 => {
                self.ASCIIHexStream_reset(this.cast::<ASCIIHexStream>());
            }
            8 => {
                self.ASCII85Stream_reset(this.cast::<ASCII85Stream>());
            }
            9 => {
                self.LZWStream_reset(this.cast::<LZWStream>());
            }
            10 => {
                self.RunLengthStream_reset(this.cast::<RunLengthStream>());
            }
            11 => {
                self.CCITTFaxStream_reset(this.cast::<CCITTFaxStream>());
            }
            12 => {
                self.DCTStream_reset(this.cast::<DCTStream>());
            }
            13 => {
                self.FlateStream_reset(this.cast::<FlateStream>());
            }
            90 => {
                self.JBIG2Stream_reset(this.cast::<JBIG2Stream>());
            }
            94 => {
                self.JPXStream_reset(this.cast::<JPXStream>());
            }
            6 => {
                self.EmbedStream_reset(this.cast::<EmbedStream>());
            }
            15 => {
                self.BufStream_reset(this.cast::<BufStream>());
            }
            _ => {}
        }
    }

    pub(crate) fn Stream_getChar_virtual(&mut self, this: Ptr<Stream>) -> i32 {
        match self.external.c.memory.get(this.class()) {
            87 => {
                return self.DecryptStream_getChar(this.cast::<DecryptStream>());
            }
            5 => {
                return self.MemStream_getChar(this.cast::<MemStream>());
            }
            4 => {
                return self.FileStream_getChar(this.cast::<FileStream>());
            }
            14 => {
                return self.EOFStream_getChar(this.cast::<EOFStream>());
            }
            7 => {
                return self.ASCIIHexStream_getChar(this.cast::<ASCIIHexStream>());
            }
            8 => {
                return self.ASCII85Stream_getChar(this.cast::<ASCII85Stream>());
            }
            9 => {
                return self.LZWStream_getChar(this.cast::<LZWStream>());
            }
            10 => {
                return self.RunLengthStream_getChar(this.cast::<RunLengthStream>());
            }
            11 => {
                return self.CCITTFaxStream_getChar(this.cast::<CCITTFaxStream>());
            }
            12 => {
                return self.DCTStream_getChar(this.cast::<DCTStream>());
            }
            13 => {
                return self.FlateStream_getChar(this.cast::<FlateStream>());
            }
            90 => {
                return self.JBIG2Stream_getChar(this.cast::<JBIG2Stream>());
            }
            94 => {
                return self.JPXStream_getChar(this.cast::<JPXStream>());
            }
            6 => {
                return self.EmbedStream_getChar(this.cast::<EmbedStream>());
            }
            15 => {
                return self.BufStream_getChar(this.cast::<BufStream>());
            }
            _ => {}
        }
        unreachable!("C gives this no value")
    }

    fn GfxFont_isCIDFont_virtual(&mut self, this: Ptr<GfxFont>) -> i32 {
        match self.external.c.memory.get(this.class()) {
            35 | 36 => {
                return self.GfxFont_isCIDFont(this);
            }
            37 => {
                return self.GfxCIDFont_isCIDFont(this.cast::<GfxCIDFont>());
            }
            _ => {}
        }
        unreachable!("C gives this no value")
    }

    pub(crate) fn Stream_copy_virtual(&mut self, this: Ptr<Stream>) -> Ptr<Stream> {
        match self.external.c.memory.get(this.class()) {
            87 => {
                return self.DecryptStream_copy(this.cast::<DecryptStream>());
            }
            5 => {
                return self.MemStream_copy(this.cast::<MemStream>());
            }
            4 => {
                return self.FileStream_copy(this.cast::<FileStream>());
            }
            14 => {
                return self.EOFStream_copy(this.cast::<EOFStream>());
            }
            7 => {
                return self.ASCIIHexStream_copy(this.cast::<ASCIIHexStream>());
            }
            8 => {
                return self.ASCII85Stream_copy(this.cast::<ASCII85Stream>());
            }
            9 => {
                return self.LZWStream_copy(this.cast::<LZWStream>());
            }
            10 => {
                return self.RunLengthStream_copy(this.cast::<RunLengthStream>());
            }
            11 => {
                return self.CCITTFaxStream_copy(this.cast::<CCITTFaxStream>());
            }
            12 => {
                return self.DCTStream_copy(this.cast::<DCTStream>());
            }
            13 => {
                return self.FlateStream_copy(this.cast::<FlateStream>());
            }
            90 => {
                return self.JBIG2Stream_copy(this.cast::<JBIG2Stream>());
            }
            94 => {
                return self.JPXStream_copy(this.cast::<JPXStream>());
            }
            6 => {
                return self.EmbedStream_copy(this.cast::<EmbedStream>());
            }
            15 => {
                return self.BufStream_copy(this.cast::<BufStream>());
            }
            _ => {}
        }
        unreachable!("C gives this no value")
    }

    pub(crate) fn Stream_drop_virtual(&mut self, this: Ptr<Stream>) {
        match self.external.c.memory.get(this.class()) {
            87 => {
                self.DecryptStream_drop(this.cast::<DecryptStream>());
            }
            5 => {
                self.MemStream_drop(this.cast::<MemStream>());
            }
            4 => {
                self.FileStream_drop(this.cast::<FileStream>());
            }
            14 => {
                self.EOFStream_drop(this.cast::<EOFStream>());
            }
            3 => {
                self.FilterStream_drop(this.cast::<FilterStream>());
            }
            2 => {
                self.BaseStream_drop(this.cast::<BaseStream>());
            }
            7 => {
                self.ASCIIHexStream_drop(this.cast::<ASCIIHexStream>());
            }
            8 => {
                self.ASCII85Stream_drop(this.cast::<ASCII85Stream>());
            }
            9 => {
                self.LZWStream_drop(this.cast::<LZWStream>());
            }
            10 => {
                self.RunLengthStream_drop(this.cast::<RunLengthStream>());
            }
            11 => {
                self.CCITTFaxStream_drop(this.cast::<CCITTFaxStream>());
            }
            12 => {
                self.DCTStream_drop(this.cast::<DCTStream>());
            }
            13 => {
                self.FlateStream_drop(this.cast::<FlateStream>());
            }
            90 => {
                self.JBIG2Stream_drop(this.cast::<JBIG2Stream>());
            }
            94 => {
                self.JPXStream_drop(this.cast::<JPXStream>());
            }
            1 => {
                self.Stream_drop(this);
            }
            6 => {
                self.EmbedStream_drop(this.cast::<EmbedStream>());
            }
            15 => {
                self.BufStream_drop(this.cast::<BufStream>());
            }
            _ => {}
        }
    }

    fn GfxFont_drop_virtual(&mut self, this: Ptr<GfxFont>) {
        match self.external.c.memory.get(this.class()) {
            36 => {
                self.Gfx8BitFont_drop(this.cast::<Gfx8BitFont>());
            }
            37 => {
                self.GfxCIDFont_drop(this.cast::<GfxCIDFont>());
            }
            35 => {
                self.GfxFont_drop(this);
            }
            _ => {}
        }
    }

    pub(crate) fn Stream_getPos_virtual(&mut self, this: Ptr<Stream>) -> i64 {
        match self.external.c.memory.get(this.class()) {
            3 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 87 | 90 | 94 => {
                return self.FilterStream_getPos(this.cast::<FilterStream>());
            }
            5 => {
                return self.MemStream_getPos(this.cast::<MemStream>());
            }
            4 => {
                return self.FileStream_getPos(this.cast::<FileStream>());
            }
            6 => {
                return self.EmbedStream_getPos(this.cast::<EmbedStream>());
            }
            _ => {}
        }
        unreachable!("C gives this no value")
    }

    pub(crate) fn Stream_getBaseStream_virtual(&mut self, this: Ptr<Stream>) -> Ptr<BaseStream> {
        match self.external.c.memory.get(this.class()) {
            3 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 87 | 90 | 94 => {
                return self.FilterStream_getBaseStream(this.cast::<FilterStream>());
            }
            2 | 4 | 5 | 6 => {
                return self.BaseStream_getBaseStream(this.cast::<BaseStream>());
            }
            _ => {}
        }
        unreachable!("C gives this no value")
    }

    pub(crate) fn Stream_getBlock_virtual(&mut self, this: Ptr<Stream>, a1: Ptr<i8>, a2: i32) -> i32 {
        match self.external.c.memory.get(this.class()) {
            1 | 2 | 3 | 7 | 8 | 15 | 87 | 94 => {
                return self.Stream_getBlock(this, a1, a2);
            }
            5 => {
                return self.MemStream_getBlock(this.cast::<MemStream>(), a1, a2);
            }
            4 => {
                return self.FileStream_getBlock(this.cast::<FileStream>(), a1, a2);
            }
            14 => {
                return self.EOFStream_getBlock(this.cast::<EOFStream>(), a1, a2);
            }
            9 => {
                return self.LZWStream_getBlock(this.cast::<LZWStream>(), a1, a2);
            }
            10 => {
                return self.RunLengthStream_getBlock(this.cast::<RunLengthStream>(), a1, a2);
            }
            11 => {
                return self.CCITTFaxStream_getBlock(this.cast::<CCITTFaxStream>(), a1, a2);
            }
            12 => {
                return self.DCTStream_getBlock(this.cast::<DCTStream>(), a1, a2);
            }
            13 => {
                return self.FlateStream_getBlock(this.cast::<FlateStream>(), a1, a2);
            }
            90 => {
                return self.JBIG2Stream_getBlock(this.cast::<JBIG2Stream>(), a1, a2);
            }
            6 => {
                return self.EmbedStream_getBlock(this.cast::<EmbedStream>(), a1, a2);
            }
            _ => {}
        }
        unreachable!("C gives this no value")
    }

    pub(crate) fn Stream_lookChar_virtual(&mut self, this: Ptr<Stream>) -> i32 {
        match self.external.c.memory.get(this.class()) {
            87 => {
                return self.DecryptStream_lookChar(this.cast::<DecryptStream>());
            }
            5 => {
                return self.MemStream_lookChar(this.cast::<MemStream>());
            }
            4 => {
                return self.FileStream_lookChar(this.cast::<FileStream>());
            }
            14 => {
                return self.EOFStream_lookChar(this.cast::<EOFStream>());
            }
            7 => {
                return self.ASCIIHexStream_lookChar(this.cast::<ASCIIHexStream>());
            }
            8 => {
                return self.ASCII85Stream_lookChar(this.cast::<ASCII85Stream>());
            }
            9 => {
                return self.LZWStream_lookChar(this.cast::<LZWStream>());
            }
            10 => {
                return self.RunLengthStream_lookChar(this.cast::<RunLengthStream>());
            }
            11 => {
                return self.CCITTFaxStream_lookChar(this.cast::<CCITTFaxStream>());
            }
            12 => {
                return self.DCTStream_lookChar(this.cast::<DCTStream>());
            }
            13 => {
                return self.FlateStream_lookChar(this.cast::<FlateStream>());
            }
            90 => {
                return self.JBIG2Stream_lookChar(this.cast::<JBIG2Stream>());
            }
            94 => {
                return self.JPXStream_lookChar(this.cast::<JPXStream>());
            }
            6 => {
                return self.EmbedStream_lookChar(this.cast::<EmbedStream>());
            }
            15 => {
                return self.BufStream_lookChar(this.cast::<BufStream>());
            }
            _ => {}
        }
        unreachable!("C gives this no value")
    }

    pub(crate) fn BaseStream_moveStart_virtual(&mut self, this: Ptr<BaseStream>, a1: i32) {
        match self.external.c.memory.get(this.cast::<Stream>().class()) {
            5 => {
                self.MemStream_moveStart(this.cast::<MemStream>(), a1);
            }
            4 => {
                self.FileStream_moveStart(this.cast::<FileStream>(), a1);
            }
            6 => {
                self.EmbedStream_moveStart(this.cast::<EmbedStream>(), a1);
            }
            _ => {}
        }
    }

    pub(crate) fn Stream_close_virtual(&mut self, this: Ptr<Stream>) {
        match self.external.c.memory.get(this.class()) {
            3 | 7 | 8 | 9 | 10 | 11 | 13 | 14 | 15 | 87 => {
                self.FilterStream_close(this.cast::<FilterStream>());
            }
            5 => {
                self.MemStream_close(this.cast::<MemStream>());
            }
            1 | 2 | 4 | 6 => {
                self.Stream_close(this);
            }
            12 => {
                self.DCTStream_close(this.cast::<DCTStream>());
            }
            90 => {
                self.JBIG2Stream_close(this.cast::<JBIG2Stream>());
            }
            94 => {
                self.JPXStream_close(this.cast::<JPXStream>());
            }
            _ => {}
        }
    }

    pub(crate) fn Stream_setPos_virtual(&mut self, this: Ptr<Stream>, a1: i64, a2: i32) {
        match self.external.c.memory.get(this.class()) {
            3 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 87 | 90 | 94 => {
                self.FilterStream_setPos(this.cast::<FilterStream>(), a1, a2);
            }
            5 => {
                self.MemStream_setPos(this.cast::<MemStream>(), a1, a2);
            }
            4 => {
                self.FileStream_setPos(this.cast::<FileStream>(), a1, a2);
            }
            6 => {
                self.EmbedStream_setPos(this.cast::<EmbedStream>(), a1, a2);
            }
            _ => {}
        }
    }

    pub(crate) fn Stream_discardChars_virtual(&mut self, this: Ptr<Stream>, a1: u32) -> u32 {
        match self.external.c.memory.get(this.class()) {
            1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 87 | 90 | 94 => {
                return self.Stream_discardChars(this, a1);
            }
            _ => {}
        }
        unreachable!("C gives this no value")
    }

    pub(crate) fn BaseStream_getStart_virtual(&mut self, this: Ptr<BaseStream>) -> i64 {
        match self.external.c.memory.get(this.cast::<Stream>().class()) {
            5 => {
                return self.MemStream_getStart(this.cast::<MemStream>());
            }
            4 => {
                return self.FileStream_getStart(this.cast::<FileStream>());
            }
            6 => {
                return self.EmbedStream_getStart(this.cast::<EmbedStream>());
            }
            _ => {}
        }
        unreachable!("C gives this no value")
    }

    fn LinkAction_drop_virtual(&mut self, this: Ptr<LinkAction>) {
        match self.external.c.memory.get(this.class()) {
            22 => {
                self.LinkGoTo_drop(this.cast::<LinkGoTo>());
            }
            23 => {
                self.LinkGoToR_drop(this.cast::<LinkGoToR>());
            }
            24 => {
                self.LinkLaunch_drop(this.cast::<LinkLaunch>());
            }
            25 => {
                self.LinkURI_drop(this.cast::<LinkURI>());
            }
            26 => {
                self.LinkNamed_drop(this.cast::<LinkNamed>());
            }
            27 => {
                self.LinkMovie_drop(this.cast::<LinkMovie>());
            }
            28 => {
                self.LinkJavaScript_drop(this.cast::<LinkJavaScript>());
            }
            29 => {
                self.LinkSubmitForm_drop(this.cast::<LinkSubmitForm>());
            }
            30 => {
                self.LinkHide_drop(this.cast::<LinkHide>());
            }
            31 => {
                self.LinkUnknown_drop(this.cast::<LinkUnknown>());
            }
            21 => {
                self.LinkAction_drop(this);
            }
            _ => {}
        }
    }

    pub(crate) fn Stream_getRawChar_virtual(&mut self, this: Ptr<Stream>) -> i32 {
        match self.external.c.memory.get(this.class()) {
            1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 10 | 11 | 12 | 14 | 15 | 87 | 90 | 94 => {
                return self.Stream_getRawChar(this);
            }
            9 => {
                return self.LZWStream_getRawChar(this.cast::<LZWStream>());
            }
            13 => {
                return self.FlateStream_getRawChar(this.cast::<FlateStream>());
            }
            _ => {}
        }
        unreachable!("C gives this no value")
    }

    pub(crate) fn LinkAction_isOk_virtual(&mut self, this: Ptr<LinkAction>) -> i32 {
        match self.external.c.memory.get(this.class()) {
            22 => {
                return self.LinkGoTo_isOk(this.cast::<LinkGoTo>());
            }
            23 => {
                return self.LinkGoToR_isOk(this.cast::<LinkGoToR>());
            }
            24 => {
                return self.LinkLaunch_isOk(this.cast::<LinkLaunch>());
            }
            25 => {
                return self.LinkURI_isOk(this.cast::<LinkURI>());
            }
            26 => {
                return self.LinkNamed_isOk(this.cast::<LinkNamed>());
            }
            27 => {
                return self.LinkMovie_isOk(this.cast::<LinkMovie>());
            }
            28 => {
                return self.LinkJavaScript_isOk(this.cast::<LinkJavaScript>());
            }
            29 => {
                return self.LinkSubmitForm_isOk(this.cast::<LinkSubmitForm>());
            }
            30 => {
                return self.LinkHide_isOk(this.cast::<LinkHide>());
            }
            31 => {
                return self.LinkUnknown_isOk(this.cast::<LinkUnknown>());
            }
            _ => {}
        }
        unreachable!("C gives this no value")
    }
}
