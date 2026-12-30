//! From `writejbig2`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;
use pascal_rt::across;

impl Tex {
    pub(crate) fn comp_file_entry(&mut self, pa: Ptr<Void>, pb: Ptr<Void>, p: Ptr<Void>) -> i32 {
        self.external.c.memory.strcmp(self.external.c.memory.get(pa.cast::<Fileinfo>().filename()), self.external.c.memory.get(pb.cast::<Fileinfo>().filename()))
    }

    pub(crate) fn comp_page_entry(&mut self, pa: Ptr<Void>, pb: Ptr<Void>, p: Ptr<Void>) -> i32 {
        self.external.c.memory.get(pa.cast::<Pageinfo>().pagenum()).wrapping_sub(self.external.c.memory.get(pb.cast::<Pageinfo>().pagenum())) as i32
    }

    pub(crate) fn comp_segment_entry(&mut self, pa: Ptr<Void>, pb: Ptr<Void>, p: Ptr<Void>) -> i32 {
        self.external.c.memory.get(pa.cast::<Seginfo>().segnum()).wrapping_sub(self.external.c.memory.get(pb.cast::<Seginfo>().segnum())) as i32
    }

    fn ygetc(&mut self, stream: Ptr<IoFile>) -> i32 {
        let c: i32 = self.external.c.memory.getc(stream);
        if c < 0 {
            if c == -1 {
                self.pdftex_fail(c!(b"getc() failed; premature end of JBIG2 image file"), &[]);
            } else {
                self.pdftex_fail(c!(b"getc() failed (can't happen)"), &[]);
            }
        }
        c
    }

    fn new_fileinfo(&mut self) -> Ptr<Fileinfo> {
        let mut fip: Ptr<Fileinfo> = Ptr::null();
        fip = self.external.c.memory.xmalloc(112).cast::<Fileinfo>();
        self.external.c.memory.set(fip.file(), Ptr::null());
        self.external.c.memory.set(fip.filename(), Ptr::null());
        self.external.c.memory.set(fip.filesize(), 0);
        self.initlinkedlist(fip.pages());
        self.initlinkedlist(fip.page0());
        self.external.c.memory.set(fip.filehdrflags(), 0);
        self.external.c.memory.set(fip.sequentialaccess(), 0);
        self.external.c.memory.set(fip.numofpages(), 0);
        self.external.c.memory.set(fip.streamstart(), 0);
        self.external.c.memory.set(fip.pdfpage0objnum(), 0);
        self.external.c.memory.set(fip.phase(), 0);
        fip
    }

    fn new_pageinfo(&mut self) -> Ptr<Pageinfo> {
        let mut pip: Ptr<Pageinfo> = Ptr::null();
        pip = self.external.c.memory.xmalloc(64).cast::<Pageinfo>();
        self.initlinkedlist(pip.segments());
        self.external.c.memory.set(pip.pagenum(), 0);
        self.external.c.memory.set(pip.width(), 0);
        self.external.c.memory.set(pip.height(), 0);
        self.external.c.memory.set(pip.xres(), 0);
        self.external.c.memory.set(pip.yres(), 0);
        self.external.c.memory.set(pip.pagesegmentflags(), 0);
        self.external.c.memory.set(pip.stripinginfo(), 0);
        self.external.c.memory.set(pip.stripedheight(), 0);
        pip
    }

    fn init_seginfo(&mut self, sip: Ptr<Seginfo>) {
        self.external.c.memory.set(sip.segnum(), 0);
        self.external.c.memory.set(sip.isrefered(), 0);
        self.external.c.memory.set(sip.refers(), 0);
        self.external.c.memory.set(sip.seghdrflags(), 0);
        self.external.c.memory.set(sip.pageassocsizeflag(), 0);
        self.external.c.memory.set(sip.reftosegcount(), 0);
        self.external.c.memory.set(sip.countofrefered(), 0);
        self.external.c.memory.set(sip.fieldlen(), 0);
        self.external.c.memory.set(sip.segnumwidth(), 0);
        self.external.c.memory.set(sip.segpage(), 0);
        self.external.c.memory.set(sip.segdatalen(), 0);
        self.external.c.memory.set(sip.hdrstart(), 0);
        self.external.c.memory.set(sip.hdrend(), 0);
        self.external.c.memory.set(sip.datastart(), 0);
        self.external.c.memory.set(sip.dataend(), 0);
        self.external.c.memory.set(sip.endofstripeflag(), 0);
        self.external.c.memory.set(sip.endofpageflag(), 0);
        self.external.c.memory.set(sip.pageinfoflag(), 0);
        self.external.c.memory.set(sip.endoffileflag(), 0);
    }

    fn initlinkedlist(&mut self, lp: Ptr<List>) {
        self.external.c.memory.set(lp.first(), Ptr::null());
        self.external.c.memory.set(lp.last(), Ptr::null());
        self.external.c.memory.set(lp.tree(), Ptr::null());
    }

    fn litem_append(&mut self, lp: Ptr<List>) -> Ptr<List> {
        let mut ip: Ptr<Litem> = Ptr::null();
        ip = self.external.c.memory.xmalloc(24).cast::<Litem>();
        if self.external.c.memory.get(lp.first()).is_null() {
            self.external.c.memory.set(lp.first(), ip);
            self.external.c.memory.set(ip.prev(), Ptr::null());
        } else {
            self.external.c.memory.set(self.external.c.memory.get(lp.last()).next(), ip);
            self.external.c.memory.set(ip.prev(), self.external.c.memory.get(lp.last()));
        }
        self.external.c.memory.set(lp.last(), ip);
        self.external.c.memory.set(ip.next(), Ptr::null());
        self.external.c.memory.set(ip.d(), Ptr::null());
        lp
    }

    fn pages_maketree(&mut self, plp: Ptr<List>) {
        let mut ip: Ptr<Litem> = Ptr::null();
        let mut aa: Ptr<Ptr<Void>> = Ptr::null();
        assert!(self.external.c.memory.get(plp.tree()).is_null());
        let value = self.avl_create(COMP_PAGE_ENTRY, Ptr::null(), self.external.c.avl_xallocator);
        self.external.c.memory.set(plp.tree(), value);
        assert!(!self.external.c.memory.get(plp.tree()).is_null());
        ip = self.external.c.memory.get(plp.first());
        while !ip.is_null() {
            aa = self.avl_probe(self.external.c.memory.get(plp.tree()), self.external.c.memory.get(ip.d()).cast::<Pageinfo>().cast::<Void>());
            assert!(!aa.is_null());
            ip = self.external.c.memory.get(ip.next());
        }
    }

    fn segments_maketree(&mut self, slp: Ptr<List>) {
        let mut ip: Ptr<Litem> = Ptr::null();
        let mut aa: Ptr<Ptr<Void>> = Ptr::null();
        assert!(self.external.c.memory.get(slp.tree()).is_null());
        let value = self.avl_create(COMP_SEGMENT_ENTRY, Ptr::null(), self.external.c.avl_xallocator);
        self.external.c.memory.set(slp.tree(), value);
        assert!(!self.external.c.memory.get(slp.tree()).is_null());
        ip = self.external.c.memory.get(slp.first());
        while !ip.is_null() {
            aa = self.avl_probe(self.external.c.memory.get(slp.tree()), self.external.c.memory.get(ip.d()).cast::<Seginfo>().cast::<Void>());
            assert!(!aa.is_null());
            ip = self.external.c.memory.get(ip.next());
        }
    }

    fn find_pageinfo(&mut self, plp: Ptr<List>, pagenum: u64) -> Ptr<Pageinfo> {
        let frame = self.external.c.memory.enter();
        let tmp = self.external.c.memory.local::<Pageinfo>(1);
        self.external.c.memory.set(tmp.pagenum(), pagenum);
        assert!(!self.external.c.memory.get(plp.tree()).is_null());
        let result = self.avl_find(self.external.c.memory.get(plp.tree()), tmp.cast::<Void>()).cast::<Pageinfo>();
        self.external.c.memory.leave(frame);
        result
    }

    fn find_seginfo(&mut self, slp: Ptr<List>, segnum: u64) -> Ptr<Seginfo> {
        let frame = self.external.c.memory.enter();
        let tmp = self.external.c.memory.local::<Seginfo>(1);
        self.external.c.memory.set(tmp.segnum(), segnum);
        assert!(!self.external.c.memory.get(slp.tree()).is_null());
        let result = self.avl_find(self.external.c.memory.get(slp.tree()), tmp.cast::<Void>()).cast::<Seginfo>();
        self.external.c.memory.leave(frame);
        result
    }

    fn read2bytes(&mut self, f: Ptr<IoFile>) -> u32 {
        let c: u32 = self.ygetc(f) as u32;
        (c << 8).wrapping_add(self.ygetc(f) as u32)
    }

    fn read4bytes(&mut self, f: Ptr<IoFile>) -> u64 {
        let l: u32 = self.read2bytes(f);
        (l << 16).wrapping_add(self.read2bytes(f)) as u64
    }

    fn getstreamlen(&mut self, mut slip: Ptr<Litem>, refer: i32) -> i64 {
        let mut sip: Ptr<Seginfo> = Ptr::null();
        let mut len: i64 = 0;
        while !slip.is_null() {
            sip = self.external.c.memory.get(slip.d()).cast::<Seginfo>();
            if refer != 0 || self.external.c.memory.get(sip.isrefered()) != 0 {
                len += self.external.c.memory.get(sip.hdrend()) - self.external.c.memory.get(sip.hdrstart()) + (self.external.c.memory.get(sip.dataend()) - self.external.c.memory.get(sip.datastart()));
            }
            slip = self.external.c.memory.get(slip.next());
        }
        len
    }

    pub(crate) fn readfilehdr(&mut self, fip: Ptr<Fileinfo>) {
        let frame = self.external.c.memory.enter();
        let jbig2_id = self.external.c.memory.local::<u8>(8);
        let mut i: u32 = 0;
        self.external.c.memory.set(jbig2_id.at(0), 151);
        self.external.c.memory.set(jbig2_id.at(1), b'J');
        self.external.c.memory.set(jbig2_id.at(2), b'B');
        self.external.c.memory.set(jbig2_id.at(3), b'2');
        self.external.c.memory.set(jbig2_id.at(4), 13);
        self.external.c.memory.set(jbig2_id.at(5), 10);
        self.external.c.memory.set(jbig2_id.at(6), 26);
        self.external.c.memory.set(jbig2_id.at(7), 10);
        self.external.c.memory.xfseeko(self.external.c.memory.get(fip.file()), 0, 0, self.external.c.memory.get(fip.filename()));
        i = 0;
        while i < 8 {
            if self.ygetc(self.external.c.memory.get(fip.file())) != self.external.c.memory.get(jbig2_id.at(i)) as i32 {
                self.pdftex_fail(c!(b"readfilehdr(): reading JBIG2 image file failed: ID string missing"), &[]);
            }
            i = i.wrapping_add(1);
        }
        let value = self.ygetc(self.external.c.memory.get(fip.file())) as u32;
        self.external.c.memory.set(fip.filehdrflags(), value);
        self.external.c.memory.set(fip.sequentialaccess(), if self.external.c.memory.get(fip.filehdrflags()) & 1 != 0 { 1 } else { 0 });
        if self.external.c.memory.get(fip.sequentialaccess()) != 0 {
            self.external.c.memory.xfseeko(self.external.c.memory.get(fip.file()), 0, 2, self.external.c.memory.get(fip.filename()));
            let value_2 = self.external.c.memory.xftello(self.external.c.memory.get(fip.file()), self.external.c.memory.get(fip.filename()));
            self.external.c.memory.set(fip.filesize(), value_2);
            self.external.c.memory.xfseeko(self.external.c.memory.get(fip.file()), 9, 0, self.external.c.memory.get(fip.filename()));
        }
        if i32::from(self.external.c.memory.get(fip.filehdrflags()) >> 1 == 0) & 1 != 0 {
            let value_3 = self.read4bytes(self.external.c.memory.get(fip.file()));
            self.external.c.memory.set(fip.numofpages(), value_3);
        }
        self.external.c.memory.leave(frame);
    }

    fn readseghdr(&mut self, fip: Ptr<Fileinfo>, sip: Ptr<Seginfo>) -> i32 {
        let mut i: u32 = 0;
        let value = self.external.c.memory.xftello(self.external.c.memory.get(fip.file()), self.external.c.memory.get(fip.filename()));
        self.external.c.memory.set(sip.hdrstart(), value);
        if self.external.c.memory.get(fip.sequentialaccess()) != 0 && self.external.c.memory.get(sip.hdrstart()) == self.external.c.memory.get(fip.filesize()) {
            return 0;
        }
        let value_2 = self.read4bytes(self.external.c.memory.get(fip.file()));
        self.external.c.memory.set(sip.segnum(), value_2);
        let value_3 = self.ygetc(self.external.c.memory.get(fip.file())) as u32;
        self.external.c.memory.set(sip.seghdrflags(), value_3);
        self.checkseghdrflags(sip);
        if self.external.c.memory.get(fip.sequentialaccess()) != 0 && self.external.c.memory.get(sip.endoffileflag()) != 0 {
            return 1;
        }
        self.external.c.memory.set(sip.pageassocsizeflag(), if self.external.c.memory.get(sip.seghdrflags()) >> 6 & 1 != 0 { 1 } else { 0 });
        let value_4 = self.ygetc(self.external.c.memory.get(fip.file())) as u32;
        self.external.c.memory.set(sip.reftosegcount(), value_4);
        self.external.c.memory.set(sip.countofrefered(), self.external.c.memory.get(sip.reftosegcount()) >> 5);
        if self.external.c.memory.get(sip.countofrefered()) < 5 {
            self.external.c.memory.set(sip.fieldlen(), 1);
        } else {
            self.external.c.memory.set(sip.fieldlen(), 5_u32.wrapping_add(self.external.c.memory.get(sip.countofrefered()) / 8));
            self.external.c.memory.xfseeko(self.external.c.memory.get(fip.file()), self.external.c.memory.get(sip.fieldlen()) as i64 - 1, 1, self.external.c.memory.get(fip.filename()));
        }
        if self.external.c.memory.get(sip.segnum()) <= 256 {
            self.external.c.memory.set(sip.segnumwidth(), 1);
        } else if self.external.c.memory.get(sip.segnum()) <= 65536 {
            self.external.c.memory.set(sip.segnumwidth(), 2);
        } else {
            self.external.c.memory.set(sip.segnumwidth(), 4);
        }
        i = 0;
        while i < self.external.c.memory.get(sip.countofrefered()) {
            match self.external.c.memory.get(sip.segnumwidth()) {
                1 => {
                    self.ygetc(self.external.c.memory.get(fip.file()));
                }
                2 => {
                    self.read2bytes(self.external.c.memory.get(fip.file()));
                }
                4 => {
                    self.read4bytes(self.external.c.memory.get(fip.file()));
                }
                _ => {}
            }
            i = i.wrapping_add(1);
        }
        if self.external.c.memory.get(sip.pageassocsizeflag()) != 0 {
            let value_5 = self.read4bytes(self.external.c.memory.get(fip.file())) as i64;
            self.external.c.memory.set(sip.segpage(), value_5);
        } else {
            let value_6 = self.ygetc(self.external.c.memory.get(fip.file())) as i64;
            self.external.c.memory.set(sip.segpage(), value_6);
        }
        let value_7 = self.read4bytes(self.external.c.memory.get(fip.file()));
        self.external.c.memory.set(sip.segdatalen(), value_7);
        let value_8 = self.external.c.memory.xftello(self.external.c.memory.get(fip.file()), self.external.c.memory.get(fip.filename()));
        self.external.c.memory.set(sip.hdrend(), value_8);
        1
    }

    fn writeseghdr(&mut self, fip: Ptr<Fileinfo>, sip: Ptr<Seginfo>) {
        let mut i: u32 = 0;
        let mut referedseg: u64 = 0;
        i = 0;
        while i < 5_u32.wrapping_add(self.external.c.memory.get(sip.fieldlen())) {
            {
                if (1 + self.pdf_output.pdf_ptr) as u32 > self.pdf_output.pdf_buf_size as u32 {
                    if i32::from(self.pdf_output.pdf_os_mode) != 0 {
                        across(self.pdf_output.pdf_os_get_os_buf(1));
                    } else if 1 > self.pdf_output.pdf_buf_size as u32 {
                        self.pdftex_fail(c!(b"PDF output buffer overflowed"), &[]);
                    } else {
                        across(self.pdf_flush());
                    }
                }
                let old = self.pdf_output.pdf_ptr;
                self.pdf_output.pdf_ptr = old + 1;
                let index = old;
                self.pdf_buffer()[index as usize] = self.ygetc(self.external.c.memory.get(fip.file())) as u8;
            }
            i = i.wrapping_add(1);
        }
        i = 0;
        while i < self.external.c.memory.get(sip.countofrefered()) {
            match self.external.c.memory.get(sip.segnumwidth()) {
                1 => {
                    referedseg = self.ygetc(self.external.c.memory.get(fip.file())) as u64;
                    {
                        if (1 + self.pdf_output.pdf_ptr) as u32 > self.pdf_output.pdf_buf_size as u32 {
                            if i32::from(self.pdf_output.pdf_os_mode) != 0 {
                                across(self.pdf_output.pdf_os_get_os_buf(1));
                            } else if 1 > self.pdf_output.pdf_buf_size as u32 {
                                self.pdftex_fail(c!(b"PDF output buffer overflowed"), &[]);
                            } else {
                                across(self.pdf_flush());
                            }
                        }
                        let old_2 = self.pdf_output.pdf_ptr;
                        self.pdf_output.pdf_ptr = old_2 + 1;
                        let index_2 = old_2;
                        self.pdf_buffer()[index_2 as usize] = referedseg as u8;
                    }
                }
                2 => {
                    referedseg = self.read2bytes(self.external.c.memory.get(fip.file())) as u64;
                    {
                        if (1 + self.pdf_output.pdf_ptr) as u32 > self.pdf_output.pdf_buf_size as u32 {
                            if i32::from(self.pdf_output.pdf_os_mode) != 0 {
                                across(self.pdf_output.pdf_os_get_os_buf(1));
                            } else if 1 > self.pdf_output.pdf_buf_size as u32 {
                                self.pdftex_fail(c!(b"PDF output buffer overflowed"), &[]);
                            } else {
                                across(self.pdf_flush());
                            }
                        }
                        let old_3 = self.pdf_output.pdf_ptr;
                        self.pdf_output.pdf_ptr = old_3 + 1;
                        let index_3 = old_3;
                        self.pdf_buffer()[index_3 as usize] = (referedseg >> 8 & 255) as u8;
                    }
                    {
                        if (1 + self.pdf_output.pdf_ptr) as u32 > self.pdf_output.pdf_buf_size as u32 {
                            if i32::from(self.pdf_output.pdf_os_mode) != 0 {
                                across(self.pdf_output.pdf_os_get_os_buf(1));
                            } else if 1 > self.pdf_output.pdf_buf_size as u32 {
                                self.pdftex_fail(c!(b"PDF output buffer overflowed"), &[]);
                            } else {
                                across(self.pdf_flush());
                            }
                        }
                        let old_4 = self.pdf_output.pdf_ptr;
                        self.pdf_output.pdf_ptr = old_4 + 1;
                        let index_4 = old_4;
                        self.pdf_buffer()[index_4 as usize] = (referedseg & 255) as u8;
                    }
                }
                4 => {
                    referedseg = self.read4bytes(self.external.c.memory.get(fip.file()));
                    {
                        if (1 + self.pdf_output.pdf_ptr) as u32 > self.pdf_output.pdf_buf_size as u32 {
                            if i32::from(self.pdf_output.pdf_os_mode) != 0 {
                                across(self.pdf_output.pdf_os_get_os_buf(1));
                            } else if 1 > self.pdf_output.pdf_buf_size as u32 {
                                self.pdftex_fail(c!(b"PDF output buffer overflowed"), &[]);
                            } else {
                                across(self.pdf_flush());
                            }
                        }
                        let old_5 = self.pdf_output.pdf_ptr;
                        self.pdf_output.pdf_ptr = old_5 + 1;
                        let index_5 = old_5;
                        self.pdf_buffer()[index_5 as usize] = (referedseg >> 24 & 255) as u8;
                    }
                    {
                        if (1 + self.pdf_output.pdf_ptr) as u32 > self.pdf_output.pdf_buf_size as u32 {
                            if i32::from(self.pdf_output.pdf_os_mode) != 0 {
                                across(self.pdf_output.pdf_os_get_os_buf(1));
                            } else if 1 > self.pdf_output.pdf_buf_size as u32 {
                                self.pdftex_fail(c!(b"PDF output buffer overflowed"), &[]);
                            } else {
                                across(self.pdf_flush());
                            }
                        }
                        let old_6 = self.pdf_output.pdf_ptr;
                        self.pdf_output.pdf_ptr = old_6 + 1;
                        let index_6 = old_6;
                        self.pdf_buffer()[index_6 as usize] = (referedseg >> 16 & 255) as u8;
                    }
                    {
                        if (1 + self.pdf_output.pdf_ptr) as u32 > self.pdf_output.pdf_buf_size as u32 {
                            if i32::from(self.pdf_output.pdf_os_mode) != 0 {
                                across(self.pdf_output.pdf_os_get_os_buf(1));
                            } else if 1 > self.pdf_output.pdf_buf_size as u32 {
                                self.pdftex_fail(c!(b"PDF output buffer overflowed"), &[]);
                            } else {
                                across(self.pdf_flush());
                            }
                        }
                        let old_7 = self.pdf_output.pdf_ptr;
                        self.pdf_output.pdf_ptr = old_7 + 1;
                        let index_7 = old_7;
                        self.pdf_buffer()[index_7 as usize] = (referedseg >> 8 & 255) as u8;
                    }
                    {
                        if (1 + self.pdf_output.pdf_ptr) as u32 > self.pdf_output.pdf_buf_size as u32 {
                            if i32::from(self.pdf_output.pdf_os_mode) != 0 {
                                across(self.pdf_output.pdf_os_get_os_buf(1));
                            } else if 1 > self.pdf_output.pdf_buf_size as u32 {
                                self.pdftex_fail(c!(b"PDF output buffer overflowed"), &[]);
                            } else {
                                across(self.pdf_flush());
                            }
                        }
                        let old_8 = self.pdf_output.pdf_ptr;
                        self.pdf_output.pdf_ptr = old_8 + 1;
                        let index_8 = old_8;
                        self.pdf_buffer()[index_8 as usize] = (referedseg & 255) as u8;
                    }
                }
                _ => {}
            }
            if !self.external.c.memory.get(fip.page0().last()).is_null() && self.external.c.memory.get(sip.refers()) == 0 {
                self.markpage0seg(fip, referedseg);
            }
            i = i.wrapping_add(1);
        }
        if self.external.c.memory.get(sip.countofrefered()) > 0 {
            self.external.c.memory.set(sip.refers(), 1);
        }
        if self.external.c.memory.get(sip.pageassocsizeflag()) != 0 {
            i = 0;
            while i < 3 {
                self.ygetc(self.external.c.memory.get(fip.file()));
                {
                    if (1 + self.pdf_output.pdf_ptr) as u32 > self.pdf_output.pdf_buf_size as u32 {
                        if i32::from(self.pdf_output.pdf_os_mode) != 0 {
                            across(self.pdf_output.pdf_os_get_os_buf(1));
                        } else if 1 > self.pdf_output.pdf_buf_size as u32 {
                            self.pdftex_fail(c!(b"PDF output buffer overflowed"), &[]);
                        } else {
                            across(self.pdf_flush());
                        }
                    }
                    let old_9 = self.pdf_output.pdf_ptr;
                    self.pdf_output.pdf_ptr = old_9 + 1;
                    let index_9 = old_9;
                    self.pdf_buffer()[index_9 as usize] = 0;
                }
                i = i.wrapping_add(1);
            }
        }
        self.ygetc(self.external.c.memory.get(fip.file()));
        {
            if (1 + self.pdf_output.pdf_ptr) as u32 > self.pdf_output.pdf_buf_size as u32 {
                if i32::from(self.pdf_output.pdf_os_mode) != 0 {
                    across(self.pdf_output.pdf_os_get_os_buf(1));
                } else if 1 > self.pdf_output.pdf_buf_size as u32 {
                    self.pdftex_fail(c!(b"PDF output buffer overflowed"), &[]);
                } else {
                    across(self.pdf_flush());
                }
            }
            let old_10 = self.pdf_output.pdf_ptr;
            self.pdf_output.pdf_ptr = old_10 + 1;
            let index_10 = old_10;
            self.pdf_buffer()[index_10 as usize] = (if self.external.c.memory.get(sip.segpage()) > 0 { 1 } else { 0 }) as u8;
        }
        i = 0;
        while i < 4 {
            {
                if (1 + self.pdf_output.pdf_ptr) as u32 > self.pdf_output.pdf_buf_size as u32 {
                    if i32::from(self.pdf_output.pdf_os_mode) != 0 {
                        across(self.pdf_output.pdf_os_get_os_buf(1));
                    } else if 1 > self.pdf_output.pdf_buf_size as u32 {
                        self.pdftex_fail(c!(b"PDF output buffer overflowed"), &[]);
                    } else {
                        across(self.pdf_flush());
                    }
                }
                let old_11 = self.pdf_output.pdf_ptr;
                self.pdf_output.pdf_ptr = old_11 + 1;
                let index_11 = old_11;
                self.pdf_buffer()[index_11 as usize] = self.ygetc(self.external.c.memory.get(fip.file())) as u8;
            }
            i = i.wrapping_add(1);
        }
    }

    fn checkseghdr(&mut self, fip: Ptr<Fileinfo>, sip: Ptr<Seginfo>) {
        let mut i: u32 = 0;
        let mut referedseg: u64 = 0;
        self.external.c.memory.xfseeko(self.external.c.memory.get(fip.file()), self.external.c.memory.get(sip.fieldlen()) as i64 + 5, 1, self.external.c.memory.get(fip.filename()));
        i = 0;
        while i < self.external.c.memory.get(sip.countofrefered()) {
            match self.external.c.memory.get(sip.segnumwidth()) {
                1 => {
                    referedseg = self.ygetc(self.external.c.memory.get(fip.file())) as u64;
                }
                2 => {
                    referedseg = self.read2bytes(self.external.c.memory.get(fip.file())) as u64;
                }
                4 => {
                    referedseg = self.read4bytes(self.external.c.memory.get(fip.file()));
                }
                _ => {}
            }
            if self.external.c.memory.get(sip.refers()) == 0 {
                self.markpage0seg(fip, referedseg);
            }
            i = i.wrapping_add(1);
        }
        if self.external.c.memory.get(sip.countofrefered()) > 0 {
            self.external.c.memory.set(sip.refers(), 1);
        }
        if self.external.c.memory.get(sip.pageassocsizeflag()) != 0 {
            self.external.c.memory.xfseeko(self.external.c.memory.get(fip.file()), 8, 1, self.external.c.memory.get(fip.filename()));
        } else {
            self.external.c.memory.xfseeko(self.external.c.memory.get(fip.file()), 5, 1, self.external.c.memory.get(fip.filename()));
        }
    }

    pub(crate) fn checkseghdrflags(&mut self, sip: Ptr<Seginfo>) {
        self.external.c.memory.set(sip.endofstripeflag(), 0);
        self.external.c.memory.set(sip.endofpageflag(), 0);
        self.external.c.memory.set(sip.pageinfoflag(), 0);
        self.external.c.memory.set(sip.endoffileflag(), 0);
        match self.external.c.memory.get(sip.seghdrflags()) & 63 {
            0 | 4 | 6 | 7 | 16 | 20 | 22 | 23 | 36 | 38 | 39 | 40 | 42 | 43 => {

            }
            48 => {
                self.external.c.memory.set(sip.pageinfoflag(), 1);
            }
            49 => {
                self.external.c.memory.set(sip.endofpageflag(), 1);
            }
            50 => {
                self.external.c.memory.set(sip.endofstripeflag(), 1);
            }
            51 => {
                self.external.c.memory.set(sip.endoffileflag(), 1);
            }
            52 | 53 | 62 => {

            }
            _ => {
                self.pdftex_fail(c!(b"checkseghdrflags(): unknown segment type in JBIG2 image file"), &[]);
            }
        }
    }

    fn markpage0seg(&mut self, fip: Ptr<Fileinfo>, referedseg: u64) {
        let mut pip: Ptr<Pageinfo> = Ptr::null();
        let mut sip: Ptr<Seginfo> = Ptr::null();
        pip = self.external.c.memory.get(self.external.c.memory.get(fip.page0().first()).d()).cast::<Pageinfo>();
        sip = self.find_seginfo(pip.segments(), referedseg);
        if !sip.is_null() {
            if self.external.c.memory.get(sip.refers()) == 0 && self.external.c.memory.get(sip.countofrefered()) > 0 {
                self.checkseghdr(fip, sip);
            }
            self.external.c.memory.set(sip.isrefered(), 1);
        }
    }

    fn findstreamstart(&mut self, fip: Ptr<Fileinfo>) -> i64 {
        let frame = self.external.c.memory.enter();
        let tmp = self.external.c.memory.local::<Seginfo>(1);
        assert!(self.external.c.memory.get(fip.sequentialaccess()) == 0);
        loop {
            self.readseghdr(fip, tmp);
            if self.external.c.memory.get(tmp.endoffileflag()) != 0 {
                break;
            }
        }
        self.external.c.memory.set(fip.streamstart(), self.external.c.memory.get(tmp.hdrend()));
        self.readfilehdr(fip);
        let result = self.external.c.memory.get(fip.streamstart());
        self.external.c.memory.leave(frame);
        result
    }

    fn rd_jbig2_info(&mut self, fip: Ptr<Fileinfo>) {
        let mut seekdist: i64 = 0;
        let mut streampos: i64 = 0;
        let mut currentpage: u64 = 0;
        let mut sipavail: i32 = 0;
        let mut pip: Ptr<Pageinfo> = Ptr::null();
        let mut sip: Ptr<Seginfo> = Ptr::null();
        let mut plp: Ptr<List> = Ptr::null();
        let mut slp: Ptr<List> = Ptr::null();
        let value = self.external.c.memory.xfopen(self.external.c.memory.get(fip.filename()), c!(b"rb"));
        self.external.c.memory.set(fip.file(), value);
        self.readfilehdr(fip);
        if self.external.c.memory.get(fip.sequentialaccess()) == 0 {
            streampos = self.findstreamstart(fip);
        }
        loop {
            if sipavail == 0 {
                sip = self.external.c.memory.xmalloc(104).cast::<Seginfo>();
                sipavail = 1;
            }
            self.init_seginfo(sip);
            if self.readseghdr(fip, sip) == 0 || self.external.c.memory.get(sip.endoffileflag()) != 0 {
                break;
            }
            if self.external.c.memory.get(sip.segpage()) > 0 {
                if self.external.c.memory.get(sip.segpage()) as u64 > currentpage {
                    plp = self.litem_append(fip.pages());
                    let value_2 = self.new_pageinfo().cast::<Void>();
                    self.external.c.memory.set(self.external.c.memory.get(plp.last()).d(), value_2);
                    currentpage = self.external.c.memory.get(sip.segpage()) as u64;
                }
                pip = self.external.c.memory.get(self.external.c.memory.get(fip.pages().last()).d()).cast::<Pageinfo>();
            } else {
                if self.external.c.memory.get(fip.page0().last()).is_null() {
                    plp = self.litem_append(fip.page0());
                    let value_3 = self.new_pageinfo().cast::<Void>();
                    self.external.c.memory.set(self.external.c.memory.get(plp.last()).d(), value_3);
                }
                pip = self.external.c.memory.get(self.external.c.memory.get(fip.page0().last()).d()).cast::<Pageinfo>();
            }
            if self.external.c.memory.get(sip.endofpageflag()) == 0 {
                slp = self.litem_append(pip.segments());
                self.external.c.memory.set(self.external.c.memory.get(slp.last()).d(), sip.cast::<Void>());
                sipavail = 0;
            }
            if self.external.c.memory.get(fip.sequentialaccess()) == 0 {
                self.external.c.memory.set(sip.datastart(), streampos);
            } else {
                self.external.c.memory.set(sip.datastart(), self.external.c.memory.get(sip.hdrend()));
            }
            self.external.c.memory.set(sip.dataend(), (self.external.c.memory.get(sip.datastart()) as u64).wrapping_add(self.external.c.memory.get(sip.segdatalen())) as i64);
            if self.external.c.memory.get(fip.sequentialaccess()) == 0 && (self.external.c.memory.get(sip.pageinfoflag()) != 0 || self.external.c.memory.get(sip.endofstripeflag()) != 0) {
                self.external.c.memory.xfseeko(self.external.c.memory.get(fip.file()), self.external.c.memory.get(sip.datastart()), 0, self.external.c.memory.get(fip.filename()));
            }
            seekdist = self.external.c.memory.get(sip.segdatalen()) as i64;
            if self.external.c.memory.get(sip.pageinfoflag()) != 0 {
                self.external.c.memory.set(pip.pagenum(), self.external.c.memory.get(sip.segpage()) as u64);
                let value_4 = self.read4bytes(self.external.c.memory.get(fip.file())) as u32;
                self.external.c.memory.set(pip.width(), value_4);
                let value_5 = self.read4bytes(self.external.c.memory.get(fip.file())) as u32;
                self.external.c.memory.set(pip.height(), value_5);
                let value_6 = self.read4bytes(self.external.c.memory.get(fip.file())) as u32;
                self.external.c.memory.set(pip.xres(), value_6);
                let value_7 = self.read4bytes(self.external.c.memory.get(fip.file())) as u32;
                self.external.c.memory.set(pip.yres(), value_7);
                let value_8 = self.ygetc(self.external.c.memory.get(fip.file())) as u32;
                self.external.c.memory.set(pip.pagesegmentflags(), value_8);
                let value_9 = self.read2bytes(self.external.c.memory.get(fip.file()));
                self.external.c.memory.set(pip.stripinginfo(), value_9);
                seekdist -= 19;
            }
            if self.external.c.memory.get(sip.endofstripeflag()) != 0 {
                let value_10 = self.read4bytes(self.external.c.memory.get(fip.file())) as u32;
                self.external.c.memory.set(pip.stripedheight(), value_10);
                seekdist -= 4;
            }
            if self.external.c.memory.get(fip.sequentialaccess()) == 0 && (self.external.c.memory.get(sip.pageinfoflag()) != 0 || self.external.c.memory.get(sip.endofstripeflag()) != 0) {
                self.external.c.memory.xfseeko(self.external.c.memory.get(fip.file()), self.external.c.memory.get(sip.hdrend()), 0, self.external.c.memory.get(fip.filename()));
            }
            if self.external.c.memory.get(fip.sequentialaccess()) == 0 {
                streampos = (streampos as u64).wrapping_add(self.external.c.memory.get(sip.segdatalen())) as i64;
            }
            if self.external.c.memory.get(fip.sequentialaccess()) != 0 {
                self.external.c.memory.xfseeko(self.external.c.memory.get(fip.file()), seekdist, 1, self.external.c.memory.get(fip.filename()));
            }
            if self.external.c.memory.get(sip.endofpageflag()) != 0 && currentpage != 0 && self.external.c.memory.get(pip.stripinginfo()) >> 15 != 0 {
                self.external.c.memory.set(pip.height(), self.external.c.memory.get(pip.stripedheight()));
            }
        }
        self.external.c.memory.set(fip.phase(), 1);
        if sipavail != 0 {
            if !sip.is_null() {
                self.external.c.memory.free(sip.cast::<Void>());
            }
            sip = Ptr::null();
        }
        self.external.c.memory.xfclose(self.external.c.memory.get(fip.file()), self.external.c.memory.get(fip.filename()));
    }

    fn wr_jbig2(&mut self, fip: Ptr<Fileinfo>, page: u64) {
        let mut slip: Ptr<Litem> = Ptr::null();
        let mut pip: Ptr<Pageinfo> = Ptr::null();
        let mut sip: Ptr<Seginfo> = Ptr::null();
        let mut i: i64 = 0;
        if page > 0 {
            pip = self.find_pageinfo(fip.pages(), page);
            assert!(!pip.is_null());
            self.pdf_puts(c!(b"/Type /XObject\n"));
            self.pdf_puts(c!(b"/Subtype /Image\n"));
            self.pdf_printf(c!(b"/Width %i\n"), &[self.external.c.memory.get(pip.width()).into()]);
            self.pdf_printf(c!(b"/Height %i\n"), &[self.external.c.memory.get(pip.height()).into()]);
            self.pdf_puts(c!(b"/ColorSpace /DeviceGray\n"));
            self.pdf_puts(c!(b"/BitsPerComponent 1\n"));
            let value = self.getstreamlen(self.external.c.memory.get(pip.segments().first()), 1);
            self.pdf_printf(c!(b"/Length %ld\n"), &[value.into()]);
            self.pdf_puts(c!(b"/Filter [/JBIG2Decode]\n"));
            if !self.external.c.memory.get(fip.page0().last()).is_null() {
                if self.external.c.memory.get(fip.pdfpage0objnum()) == 0 {
                    across(self.pdf_create_obj(0, 0));
                    self.external.c.memory.set(fip.pdfpage0objnum(), self.pdf_objects.obj_ptr as u64);
                }
                self.pdf_printf(c!(b"/DecodeParms [<< /JBIG2Globals %lu 0 R >>]\n"), &[self.external.c.memory.get(fip.pdfpage0objnum()).into()]);
            }
        } else {
            pip = self.find_pageinfo(fip.page0(), page);
            assert!(!pip.is_null());
            across(self.pdf_begin_dict(self.external.c.memory.get(fip.pdfpage0objnum()) as i32, 0));
            let value_2 = self.getstreamlen(self.external.c.memory.get(pip.segments().first()), 0);
            self.pdf_printf(c!(b"/Length %ld\n"), &[value_2.into()]);
        }
        self.pdf_puts(c!(b">>\n"));
        self.pdf_puts(c!(b"stream\n"));
        let value_3 = self.external.c.memory.xfopen(self.external.c.memory.get(fip.filename()), c!(b"rb"));
        self.external.c.memory.set(fip.file(), value_3);
        slip = self.external.c.memory.get(pip.segments().first());
        while !slip.is_null() {
            sip = self.external.c.memory.get(slip.d()).cast::<Seginfo>();
            if self.external.c.memory.get(sip.isrefered()) != 0 || page > 0 {
                self.external.c.memory.xfseeko(self.external.c.memory.get(fip.file()), self.external.c.memory.get(sip.hdrstart()), 0, self.external.c.memory.get(fip.filename()));
                self.writeseghdr(fip, sip);
                self.external.c.memory.xfseeko(self.external.c.memory.get(fip.file()), self.external.c.memory.get(sip.datastart()), 0, self.external.c.memory.get(fip.filename()));
                i = self.external.c.memory.get(sip.datastart());
                while i < self.external.c.memory.get(sip.dataend()) {
                    {
                        if (1 + self.pdf_output.pdf_ptr) as u32 > self.pdf_output.pdf_buf_size as u32 {
                            if i32::from(self.pdf_output.pdf_os_mode) != 0 {
                                across(self.pdf_output.pdf_os_get_os_buf(1));
                            } else if 1 > self.pdf_output.pdf_buf_size as u32 {
                                self.pdftex_fail(c!(b"PDF output buffer overflowed"), &[]);
                            } else {
                                across(self.pdf_flush());
                            }
                        }
                        let old = self.pdf_output.pdf_ptr;
                        self.pdf_output.pdf_ptr = old + 1;
                        let index = old;
                        self.pdf_buffer()[index as usize] = self.ygetc(self.external.c.memory.get(fip.file())) as u8;
                    }
                    i += 1;
                }
            }
            slip = self.external.c.memory.get(slip.next());
        }
        across(self.pdf_end_stream());
        self.external.c.memory.xfclose(self.external.c.memory.get(fip.file()), self.external.c.memory.get(fip.filename()));
    }

    pub(crate) fn read_jbig2_info(&mut self, img: i32) {
        let frame = self.external.c.memory.enter();
        let tmp = self.external.c.memory.local::<Fileinfo>(1);
        let mut fip: Ptr<Fileinfo> = Ptr::null();
        let mut pip: Ptr<Pageinfo> = Ptr::null();
        let mut aa: Ptr<Ptr<Void>> = Ptr::null();
        if self.external.c.memory.get(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().jbig2()).selected_page()) < 1 {
            self.pdftex_fail(c!(b"read_jbig2_info(): page %d not in JBIG2 image file; page must be > 0"), &[self.external.c.memory.get(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().jbig2()).selected_page()).into()]);
        }
        if self.external.c.file_tree.is_null() {
            self.external.c.file_tree = self.avl_create(COMP_FILE_ENTRY, Ptr::null(), self.external.c.avl_xallocator);
            assert!(!self.external.c.file_tree.is_null());
        }
        self.external.c.memory.set(tmp.filename(), self.external.c.memory.get(self.external.c.image_array.at(img).image_name()));
        fip = self.avl_find(self.external.c.file_tree, tmp.cast::<Void>()).cast::<Fileinfo>();
        if fip.is_null() {
            fip = self.new_fileinfo();
            let value = self.external.c.memory.xstrdup(self.external.c.memory.get(self.external.c.image_array.at(img).image_name()));
            self.external.c.memory.set(fip.filename(), value);
            aa = self.avl_probe(self.external.c.file_tree, fip.cast::<Void>());
            assert!(!aa.is_null());
        }
        if self.external.c.memory.get(fip.phase()) == 0 {
            self.rd_jbig2_info(fip);
            self.pages_maketree(fip.pages());
            if !self.external.c.memory.get(fip.page0().last()).is_null() {
                self.pages_maketree(fip.page0());
                pip = self.external.c.memory.get(self.external.c.memory.get(fip.page0().first()).d()).cast::<Pageinfo>();
                self.segments_maketree(pip.segments());
            }
        }
        pip = self.find_pageinfo(fip.pages(), self.external.c.memory.get(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().jbig2()).selected_page()) as u64);
        if pip.is_null() {
            self.pdftex_fail(c!(b"read_jbig2_info(): page %d not found in JBIG2 image file"), &[self.external.c.memory.get(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().jbig2()).selected_page()).into()]);
        }
        self.external.c.memory.set(self.external.c.image_array.at(img).num_pages(), self.external.c.memory.get(fip.numofpages()) as i32);
        self.external.c.memory.set(self.external.c.image_array.at(img).width(), self.external.c.memory.get(pip.width()) as i32);
        self.external.c.memory.set(self.external.c.image_array.at(img).height(), self.external.c.memory.get(pip.height()) as i32);
        self.external.c.memory.set(self.external.c.image_array.at(img).x_res(), (self.external.c.memory.get(pip.xres()) as f64 * 0.025399999999999999 + 0.5) as i32);
        self.external.c.memory.set(self.external.c.image_array.at(img).y_res(), (self.external.c.memory.get(pip.yres()) as f64 * 0.025399999999999999 + 0.5) as i32);
        self.external.c.memory.leave(frame);
    }

    pub(crate) fn write_jbig2(&mut self, img: i32) {
        let frame = self.external.c.memory.enter();
        let tmp = self.external.c.memory.local::<Fileinfo>(1);
        let mut fip: Ptr<Fileinfo> = Ptr::null();
        let mut pip: Ptr<Pageinfo> = Ptr::null();
        assert!(!self.external.c.file_tree.is_null());
        self.external.c.memory.set(tmp.filename(), self.external.c.memory.get(self.external.c.image_array.at(img).image_name()));
        fip = self.avl_find(self.external.c.file_tree, tmp.cast::<Void>()).cast::<Fileinfo>();
        assert!(!fip.is_null());
        assert!(self.external.c.memory.get(fip.phase()) == 1);
        pip = self.find_pageinfo(fip.pages(), self.external.c.memory.get(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().jbig2()).selected_page()) as u64);
        assert!(!pip.is_null());
        self.wr_jbig2(fip, self.external.c.memory.get(pip.pagenum()));
        self.external.c.memory.leave(frame);
    }

    pub(crate) fn flushjbig2page0objects(&mut self) {
        let frame = self.external.c.memory.enter();
        let t = self.external.c.memory.local::<AvlTraverser>(1);
        let mut fip: Ptr<Fileinfo> = Ptr::null();
        if !self.external.c.file_tree.is_null() {
            self.avl_t_init(t, self.external.c.file_tree);
            fip = self.avl_t_first(t, self.external.c.file_tree).cast::<Fileinfo>();
            while !fip.is_null() {
                if !self.external.c.memory.get(fip.page0().last()).is_null() {
                    self.wr_jbig2(fip, 0);
                }
                fip = self.avl_t_next(t).cast::<Fileinfo>();
            }
        }
        self.external.c.memory.leave(frame);
    }
}
