//! From `XFAScanner`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    pub(crate) fn XFAScanner_load(&mut self, xfaObj: Ptr<Object>) -> Ptr<XFAScanner> {
        let frame = self.external.c.memory.enter();
        let _iter = self.external.c.memory.local::<Ptr<GHashIter>>(1);
        let _key = self.external.c.memory.local::<Ptr<GString>>(1);
        let _p = self.external.c.memory.local::<Ptr<Void>>(1);
        let xfaData: Ptr<GString> = self.XFAScanner_readXFAStreams(xfaObj);
        if xfaData.is_null() {
            let result = Ptr::null();
            self.external.c.memory.leave(frame);
            return result;
        }
        let value = self.GString_getCString(xfaData);
        let value_2 = self.GString_getLength(xfaData) as u32;
        let xml: Ptr<ZxDoc> = self.ZxDoc_loadMem(value, value_2);
        self.GString_delete(xfaData);
        if xml.is_null() {
            self.c_error(1, -1, c!(b"Invalid XML in XFA form"), &[]);
            let result_2 = Ptr::null();
            self.external.c.memory.leave(frame);
            return result_2;
        }
        let scanner: Ptr<XFAScanner> = self.XFAScanner_new();
        if !self.ZxDoc_getRoot(xml).is_null() {
            let value_3 = self.ZxDoc_getRoot(xml);
            let formValues: Ptr<GHash> = self.XFAScanner_scanFormValues(scanner, value_3);
            let mut dataElem: Ptr<ZxElement> = Ptr::null();
            let value_4 = self.ZxDoc_getRoot(xml).cast::<ZxNode>();
            let datasets: Ptr<ZxElement> = self.ZxNode_findFirstChildElement(value_4, c!(b"xfa:datasets"));
            if !datasets.is_null() {
                dataElem = self.ZxNode_findFirstChildElement(datasets.cast::<ZxNode>(), c!(b"xfa:data"));
            }
            let value_5 = self.ZxDoc_getRoot(xml).cast::<ZxNode>();
            let tmpl: Ptr<ZxElement> = self.ZxNode_findFirstChildElement(value_5, c!(b"template"));
            if !tmpl.is_null() {
                self.XFAScanner_scanNode(scanner, tmpl, Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), dataElem, formValues);
            }
            loop {
                let _hash: Ptr<GHash> = formValues;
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
        }
        self.ZxDoc_delete(xml);
        let result_3 = scanner;
        self.external.c.memory.leave(frame);
        result_3
    }

    fn XFAScanner_readXFAStreams(&mut self, xfaObj: Ptr<Object>) -> Ptr<GString> {
        let frame = self.external.c.memory.enter();
        let buf = self.external.c.memory.local::<i8>(4096);
        let obj = self.external.c.memory.local::<Object>(1);
        let data: Ptr<GString> = self.GString_new();
        let mut n: i32 = 0;
        if self.Object_isStream(xfaObj) != 0 {
            self.Object_streamReset(xfaObj);
            while {
                let value = self.Object_getStream(xfaObj);
                n = self.Stream_getBlock_virtual(value, buf, 4096);
                n > 0
            } {
                self.GString_append_4(data, buf, n);
            }
        } else if self.Object_isArray(xfaObj) != 0 {
            let mut i: i32 = 1;
            while i < self.Object_arrayGetLength(xfaObj) {
                self.Object_init(obj);
                let value_2 = self.Object_arrayGet(xfaObj, i, obj, 0);
                if self.Object_isStream(value_2) == 0 {
                    self.c_error(1, -1, c!(b"XFA array element is wrong type"), &[]);
                    self.Object_free(obj);
                    self.GString_delete(data);
                    let result = Ptr::null();
                    self.external.c.memory.leave(frame);
                    return result;
                }
                self.Object_streamReset(obj);
                while {
                    let value_3 = self.Object_getStream(obj);
                    n = self.Stream_getBlock_virtual(value_3, buf, 4096);
                    n > 0
                } {
                    self.GString_append_4(data, buf, n);
                }
                self.Object_free(obj);
                i += 2;
            }
        } else {
            self.c_error(1, -1, c!(b"XFA object is wrong type"), &[]);
            let result_2 = Ptr::null();
            self.external.c.memory.leave(frame);
            return result_2;
        }
        let result_3 = data;
        self.external.c.memory.leave(frame);
        result_3
    }

    pub(crate) fn XFAScanner_drop(&mut self, this: Ptr<XFAScanner>) {
        let frame = self.external.c.memory.enter();
        let _iter = self.external.c.memory.local::<Ptr<GHashIter>>(1);
        let _key = self.external.c.memory.local::<Ptr<GString>>(1);
        let _p = self.external.c.memory.local::<Ptr<Void>>(1);
        self.external.c.memory.set(this.class(), 73);
        loop {
            let _hash: Ptr<GHash> = self.external.c.memory.get(this.fields());
            {
                self.GHash_startIter(_hash, _iter);
                while self.GHash_getNext(_hash, _iter, _key, _p) != 0 {
                    self.XFAField_delete(self.external.c.memory.get(_p).cast::<XFAField>());
                }
                self.GHash_delete(_hash);
            }
            if !false {
                break;
            }
        }
        self.external.c.memory.leave(frame);
    }

    fn XFAScanner_new(&mut self) -> Ptr<XFAScanner> {
        let made: Ptr<XFAScanner> = self.external.c.memory.malloc(16).cast::<XFAScanner>();
        self.XFAScanner_init(made);
        made
    }

    fn ZxDoc_getRoot(&mut self, this: Ptr<ZxDoc>) -> Ptr<ZxElement> {
        self.external.c.memory.get(this.root())
    }

    fn XFAScanner_scanFormValues(&mut self, this: Ptr<XFAScanner>, xmlRoot: Ptr<ZxElement>) -> Ptr<GHash> {
        let formValues: Ptr<GHash> = self.GHash_new(1);
        let formElem: Ptr<ZxElement> = self.ZxNode_findFirstChildElement(xmlRoot.cast::<ZxNode>(), c!(b"form"));
        if !formElem.is_null() {
            self.XFAScanner_scanFormNode(this, formElem, Ptr::null(), formValues);
        }
        formValues
    }

    fn XFAScanner_scanNode(&mut self, this: Ptr<XFAScanner>, elem: Ptr<ZxElement>, parentName: Ptr<GString>, parentFullName: Ptr<GString>, nameIdx: Ptr<GHash>, fullNameIdx: Ptr<GHash>, exclGroupName: Ptr<GString>, dataElem: Ptr<ZxElement>, formValues: Ptr<GHash>) {
        let nodeName: Ptr<GString> = self.XFAScanner_getNodeName(this, elem);
        let mut childNameIdx: Ptr<GHash> = Ptr::null();
        if nameIdx.is_null() || !nodeName.is_null() {
            childNameIdx = self.GHash_new(0);
        } else {
            childNameIdx = nameIdx;
        }
        let nodeFullName: Ptr<GString> = self.XFAScanner_getNodeFullName(this, elem);
        let mut childFullNameIdx: Ptr<GHash> = Ptr::null();
        if fullNameIdx.is_null() || !nodeFullName.is_null() && self.ZxNode_isElement_2_virtual(elem.cast::<ZxNode>(), c!(b"area")) == 0 {
            childFullNameIdx = self.GHash_new(0);
        } else {
            childFullNameIdx = fullNameIdx;
        }
        let mut childName: Ptr<GString> = Ptr::null();
        if !nodeName.is_null() {
            if !parentName.is_null() {
                childName = self.GString_format(c!(b"{0:t}.{1:t}"), &[parentName.into(), nodeName.into()]);
            } else {
                childName = self.GString_copy(nodeName);
            }
            let idx: i32 = self.GHash_lookupInt(nameIdx, nodeName);
            self.GHash_replace_2(nameIdx, nodeName, idx + 1);
            if self.XFAScanner_nodeIsBindGlobal(this, elem) != 0 {
                self.GString_appendf(childName, c!(b"[0]"), &[]);
            } else {
                self.GString_appendf(childName, c!(b"[{0:d}]"), &[idx.into()]);
            }
        } else {
            childName = parentName;
        }
        let mut childFullName: Ptr<GString> = Ptr::null();
        if !nodeFullName.is_null() {
            if !parentFullName.is_null() {
                childFullName = self.GString_format(c!(b"{0:t}.{1:t}"), &[parentFullName.into(), nodeFullName.into()]);
            } else {
                childFullName = self.GString_copy(nodeFullName);
            }
            let idx: i32 = self.GHash_lookupInt(fullNameIdx, nodeFullName);
            self.GHash_replace_2(fullNameIdx, nodeFullName, idx + 1);
            self.GString_appendf(childFullName, c!(b"[{0:d}]"), &[idx.into()]);
        } else {
            childFullName = parentFullName;
        }
        if self.ZxNode_isElement_2_virtual(elem.cast::<ZxNode>(), c!(b"field")) != 0 {
            if !childName.is_null() && !childFullName.is_null() {
                self.XFAScanner_scanField(this, elem, childName, childFullName, exclGroupName, dataElem, formValues);
            }
        } else {
            let mut childExclGroupName: Ptr<GString> = Ptr::null();
            if self.ZxNode_isElement_2_virtual(elem.cast::<ZxNode>(), c!(b"exclGroup")) != 0 {
                childExclGroupName = childName;
            } else {
                childExclGroupName = Ptr::null();
            }
            let mut child: Ptr<ZxNode> = self.ZxNode_getFirstChild_virtual(elem.cast::<ZxNode>());
            while !child.is_null() {
                if self.ZxNode_isElement_virtual(child) != 0 {
                    self.XFAScanner_scanNode(this, child.cast::<ZxElement>(), childName, childFullName, childNameIdx, childFullNameIdx, childExclGroupName, dataElem, formValues);
                }
                child = self.ZxNode_getNextChild_virtual(child);
            }
        }
        if childName != parentName {
            self.GString_delete(childName);
        }
        if childFullName != parentFullName {
            self.GString_delete(childFullName);
        }
        if childNameIdx != nameIdx {
            self.GHash_delete(childNameIdx);
        }
        if childFullNameIdx != fullNameIdx {
            self.GHash_delete(childFullNameIdx);
        }
    }

    pub(crate) fn ZxDoc_delete(&mut self, object: Ptr<ZxDoc>) {
        if !object.is_null() {
            self.ZxNode_drop_virtual(object.cast::<ZxNode>());
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    fn XFAScanner_init(&mut self, this: Ptr<XFAScanner>) {
        self.external.c.memory.set(this.class(), 73);
        let value = self.GHash_new(0);
        self.external.c.memory.set(this.fields(), value);
    }

    fn XFAScanner_scanFormNode(&mut self, this: Ptr<XFAScanner>, elem: Ptr<ZxElement>, fullName: Ptr<GString>, formValues: Ptr<GHash>) {
        let fullNameIdx: Ptr<GHash> = self.GHash_new(0);
        let mut node: Ptr<ZxNode> = self.ZxNode_getFirstChild_virtual(elem.cast::<ZxNode>());
        while !node.is_null() {
            if self.ZxNode_isElement_2_virtual(node, c!(b"value")) != 0 {
                if !fullName.is_null() {
                    let child1Node: Ptr<ZxNode> = self.ZxNode_getFirstChild_virtual(node.cast::<ZxElement>().cast::<ZxNode>());
                    if !child1Node.is_null() && self.ZxNode_isElement_virtual(child1Node) != 0 {
                        let child2Node: Ptr<ZxNode> = self.ZxNode_getFirstChild_virtual(child1Node.cast::<ZxElement>().cast::<ZxNode>());
                        if !child2Node.is_null() && self.ZxNode_isCharData_virtual(child2Node) != 0 {
                            let value = self.GString_copy(fullName);
                            let value_2 = self.ZxCharData_getData(child2Node.cast::<ZxCharData>());
                            let value_3 = self.GString_copy(value_2).cast::<Void>();
                            self.GHash_add(formValues, value, value_3);
                        }
                    }
                }
            } else if self.ZxNode_isElement_virtual(node) != 0 {
                let nameAttr: Ptr<ZxAttr> = self.ZxElement_findAttr(node.cast::<ZxElement>(), c!(b"name"));
                if !nameAttr.is_null() && (self.ZxNode_isElement_2_virtual(node, c!(b"subform")) != 0 || self.ZxNode_isElement_2_virtual(node, c!(b"field")) != 0) {
                    let nodeName: Ptr<GString> = self.ZxAttr_getValue(nameAttr);
                    let mut childFullName: Ptr<GString> = Ptr::null();
                    if !fullName.is_null() {
                        childFullName = self.GString_format(c!(b"{0:t}.{1:t}"), &[fullName.into(), nodeName.into()]);
                    } else {
                        childFullName = self.GString_copy(nodeName);
                    }
                    let idx: i32 = self.GHash_lookupInt(fullNameIdx, nodeName);
                    self.GString_appendf(childFullName, c!(b"[{0:d}]"), &[idx.into()]);
                    self.GHash_replace_2(fullNameIdx, nodeName, idx + 1);
                    self.XFAScanner_scanFormNode(this, node.cast::<ZxElement>(), childFullName, formValues);
                    self.GString_delete(childFullName);
                } else if self.ZxNode_isElement_2_virtual(node, c!(b"subform")) != 0 {
                    self.XFAScanner_scanFormNode(this, node.cast::<ZxElement>(), fullName, formValues);
                }
            }
            node = self.ZxNode_getNextChild_virtual(node);
        }
        self.GHash_delete(fullNameIdx);
    }

    fn ZxNode_isElement_2(&mut self, this: Ptr<ZxNode>, type_: Ptr<i8>) -> u8 {
        0
    }

    fn XFAScanner_getNodeName(&mut self, this: Ptr<XFAScanner>, elem: Ptr<ZxElement>) -> Ptr<GString> {
        if self.ZxNode_isElement_2_virtual(elem.cast::<ZxNode>(), c!(b"template")) != 0 || self.ZxNode_isElement_2_virtual(elem.cast::<ZxNode>(), c!(b"area")) != 0 || self.ZxNode_isElement_2_virtual(elem.cast::<ZxNode>(), c!(b"draw")) != 0 {
            return Ptr::null();
        }
        if self.ZxNode_isElement_2_virtual(elem.cast::<ZxNode>(), c!(b"field")) == 0 && self.XFAScanner_nodeIsBindNone(this, elem) != 0 {
            return Ptr::null();
        }
        let nameAttr: Ptr<ZxAttr> = self.ZxElement_findAttr(elem, c!(b"name"));
        if nameAttr.is_null() {
            return Ptr::null();
        }
        self.ZxAttr_getValue(nameAttr)
    }

    fn XFAScanner_getNodeFullName(&mut self, this: Ptr<XFAScanner>, elem: Ptr<ZxElement>) -> Ptr<GString> {
        if self.ZxNode_isElement_2_virtual(elem.cast::<ZxNode>(), c!(b"template")) != 0 || self.ZxNode_isElement_2_virtual(elem.cast::<ZxNode>(), c!(b"draw")) != 0 {
            return Ptr::null();
        }
        let nameAttr: Ptr<ZxAttr> = self.ZxElement_findAttr(elem, c!(b"name"));
        if nameAttr.is_null() {
            return Ptr::null();
        }
        self.ZxAttr_getValue(nameAttr)
    }

    fn XFAScanner_nodeIsBindGlobal(&mut self, this: Ptr<XFAScanner>, elem: Ptr<ZxElement>) -> i32 {
        let bindElem: Ptr<ZxElement> = self.ZxNode_findFirstChildElement(elem.cast::<ZxNode>(), c!(b"bind"));
        if bindElem.is_null() {
            return 0;
        }
        let attr: Ptr<ZxAttr> = self.ZxElement_findAttr(bindElem, c!(b"match"));
        return i32::from(!attr.is_null() && {
            let value = self.ZxAttr_getValue(attr);
            self.GString_cmp_2(value, c!(b"global")) == 0
        });
    }

    fn XFAScanner_scanField(&mut self, this: Ptr<XFAScanner>, elem: Ptr<ZxElement>, name: Ptr<GString>, fullName: Ptr<GString>, exclGroupName: Ptr<GString>, dataElem: Ptr<ZxElement>, formValues: Ptr<GHash>) {
        let value: Ptr<GString> = self.XFAScanner_getFieldValue(this, elem, name, fullName, exclGroupName, dataElem, formValues);
        let layoutInfo: Ptr<XFAFieldLayoutInfo> = self.XFAScanner_getFieldLayoutInfo(this, elem);
        let pictureInfo: Ptr<XFAFieldPictureInfo> = self.XFAScanner_getFieldPictureInfo(this, elem);
        let barcodeInfo: Ptr<XFAFieldBarcodeInfo> = self.XFAScanner_getFieldBarcodeInfo(this, elem);
        let value_2 = self.GString_copy(name);
        let value_3 = self.GString_copy(fullName);
        let field: Ptr<XFAField> = self.XFAField_new(value_2, value_3, value, layoutInfo, pictureInfo, barcodeInfo);
        self.GHash_add(self.external.c.memory.get(this.fields()), self.external.c.memory.get(field.fullName()), field.cast::<Void>());
    }

    fn ZxNode_getFirstChild(&mut self, this: Ptr<ZxNode>) -> Ptr<ZxNode> {
        self.external.c.memory.get(this.firstChild())
    }

    fn ZxNode_getNextChild(&mut self, this: Ptr<ZxNode>) -> Ptr<ZxNode> {
        self.external.c.memory.get(this.next())
    }

    fn ZxNode_isElement(&mut self, this: Ptr<ZxNode>) -> u8 {
        0
    }

    pub(crate) fn XFAScanner_findField(&mut self, this: Ptr<XFAScanner>, acroFormFieldName: Ptr<GString>) -> Ptr<XFAField> {
        self.GHash_lookup(self.external.c.memory.get(this.fields()), acroFormFieldName).cast::<XFAField>()
    }

    pub(crate) fn XFAField_drop(&mut self, this: Ptr<XFAField>) {
        self.GString_delete(self.external.c.memory.get(this.name()));
        self.GString_delete(self.external.c.memory.get(this.fullName()));
        self.GString_delete(self.external.c.memory.get(this.value()));
        self.external.c.memory.free(self.external.c.memory.get(this.layoutInfo()).cast::<Void>());
        self.XFAFieldPictureInfo_delete(self.external.c.memory.get(this.pictureInfo()));
        self.XFAFieldBarcodeInfo_delete(self.external.c.memory.get(this.barcodeInfo()));
    }

    fn ZxNode_isCharData(&mut self, this: Ptr<ZxNode>) -> u8 {
        0
    }

    fn ZxCharData_getData(&mut self, this: Ptr<ZxCharData>) -> Ptr<GString> {
        self.external.c.memory.get(this.data())
    }

    fn ZxAttr_getValue(&mut self, this: Ptr<ZxAttr>) -> Ptr<GString> {
        self.external.c.memory.get(this.value())
    }

    fn XFAScanner_nodeIsBindNone(&mut self, this: Ptr<XFAScanner>, elem: Ptr<ZxElement>) -> i32 {
        let bindElem: Ptr<ZxElement> = self.ZxNode_findFirstChildElement(elem.cast::<ZxNode>(), c!(b"bind"));
        if bindElem.is_null() {
            return 0;
        }
        let attr: Ptr<ZxAttr> = self.ZxElement_findAttr(bindElem, c!(b"match"));
        return i32::from(!attr.is_null() && {
            let value = self.ZxAttr_getValue(attr);
            self.GString_cmp_2(value, c!(b"none")) == 0
        });
    }

    fn XFAScanner_getFieldValue(&mut self, this: Ptr<XFAScanner>, elem: Ptr<ZxElement>, name: Ptr<GString>, fullName: Ptr<GString>, exclGroupName: Ptr<GString>, dataElem: Ptr<ZxElement>, formValues: Ptr<GHash>) -> Ptr<GString> {
        let mut val: Ptr<GString> = Ptr::null();
        let value = self.GString_getCString(name);
        val = self.XFAScanner_getDatasetsValue(this, value, dataElem);
        if val.is_null() && !exclGroupName.is_null() {
            let value_2 = self.GString_getCString(exclGroupName);
            val = self.XFAScanner_getDatasetsValue(this, value_2, dataElem);
        }
        if val.is_null() {
            val = self.GHash_lookup(formValues, fullName).cast::<GString>();
        }
        if val.is_null() {
            let valueElem: Ptr<ZxElement> = self.ZxNode_findFirstChildElement(elem.cast::<ZxNode>(), c!(b"value"));
            if !valueElem.is_null() {
                let child1Node: Ptr<ZxNode> = self.ZxNode_getFirstChild_virtual(valueElem.cast::<ZxNode>());
                if !child1Node.is_null() && self.ZxNode_isElement_virtual(child1Node) != 0 {
                    let child2Node: Ptr<ZxNode> = self.ZxNode_getFirstChild_virtual(child1Node.cast::<ZxElement>().cast::<ZxNode>());
                    if !child2Node.is_null() && self.ZxNode_isCharData_virtual(child2Node) != 0 {
                        val = self.ZxCharData_getData(child2Node.cast::<ZxCharData>());
                    }
                }
            }
        }
        let mut checkbuttonItem: Ptr<GString> = Ptr::null();
        let uiElem: Ptr<ZxElement> = self.ZxNode_findFirstChildElement(elem.cast::<ZxNode>(), c!(b"ui"));
        if !uiElem.is_null() {
            let uiChild: Ptr<ZxNode> = self.ZxNode_getFirstChild_virtual(uiElem.cast::<ZxNode>());
            if !uiChild.is_null() && self.ZxNode_isElement_2_virtual(uiChild, c!(b"checkButton")) != 0 {
                let itemsElem: Ptr<ZxElement> = self.ZxNode_findFirstChildElement(elem.cast::<ZxNode>(), c!(b"items"));
                if !itemsElem.is_null() {
                    let node1: Ptr<ZxNode> = self.ZxNode_getFirstChild_virtual(itemsElem.cast::<ZxNode>());
                    if !node1.is_null() && self.ZxNode_isElement_virtual(node1) != 0 {
                        let node2: Ptr<ZxNode> = self.ZxNode_getFirstChild_virtual(node1.cast::<ZxElement>().cast::<ZxNode>());
                        if !node2.is_null() && self.ZxNode_isCharData_virtual(node2) != 0 {
                            checkbuttonItem = self.ZxCharData_getData(node2.cast::<ZxCharData>());
                        }
                    }
                }
            }
        }
        if !checkbuttonItem.is_null() && !val.is_null() {
            if self.GString_cmp(val, checkbuttonItem) != 0 {
                val = self.GString_new_2(c!(b"Off"));
            } else {
                val = self.GString_new_2(c!(b"On"));
            }
        } else if !val.is_null() {
            val = self.GString_copy(val);
        }
        val
    }

    fn XFAScanner_getFieldLayoutInfo(&mut self, this: Ptr<XFAScanner>, elem: Ptr<ZxElement>) -> Ptr<XFAFieldLayoutInfo> {
        let paraElem: Ptr<ZxElement> = self.ZxNode_findFirstChildElement(elem.cast::<ZxNode>(), c!(b"para"));
        if paraElem.is_null() {
            return Ptr::null();
        }
        let mut hAlign: u32 = 0;
        let hAlignAttr: Ptr<ZxAttr> = self.ZxElement_findAttr(paraElem, c!(b"hAlign"));
        if !hAlignAttr.is_null() {
            let value = self.ZxAttr_getValue(hAlignAttr);
            if self.GString_cmp_2(value, c!(b"left")) == 0 {
                hAlign = 0;
            } else {
                let value_2 = self.ZxAttr_getValue(hAlignAttr);
                if self.GString_cmp_2(value_2, c!(b"center")) == 0 {
                    hAlign = 1;
                } else {
                    let value_3 = self.ZxAttr_getValue(hAlignAttr);
                    if self.GString_cmp_2(value_3, c!(b"right")) == 0 {
                        hAlign = 2;
                    }
                }
            }
        }
        let mut vAlign: u32 = 0;
        let vAlignAttr: Ptr<ZxAttr> = self.ZxElement_findAttr(paraElem, c!(b"vAlign"));
        if !vAlignAttr.is_null() {
            let value_4 = self.ZxAttr_getValue(vAlignAttr);
            if self.GString_cmp_2(value_4, c!(b"top")) == 0 {
                vAlign = 0;
            } else {
                let value_5 = self.ZxAttr_getValue(vAlignAttr);
                if self.GString_cmp_2(value_5, c!(b"middle")) == 0 {
                    vAlign = 1;
                } else {
                    let value_6 = self.ZxAttr_getValue(vAlignAttr);
                    if self.GString_cmp_2(value_6, c!(b"bottom")) == 0 {
                        vAlign = 2;
                    }
                }
            }
        }
        self.XFAFieldLayoutInfo_new(hAlign, vAlign)
    }

    fn XFAScanner_getFieldPictureInfo(&mut self, this: Ptr<XFAScanner>, elem: Ptr<ZxElement>) -> Ptr<XFAFieldPictureInfo> {
        let uiElem: Ptr<ZxElement> = self.ZxNode_findFirstChildElement(elem.cast::<ZxNode>(), c!(b"ui"));
        if uiElem.is_null() {
            return Ptr::null();
        }
        let mut subtype: u32 = 0;
        if !self.ZxNode_findFirstChildElement(uiElem.cast::<ZxNode>(), c!(b"dateTimeEdit")).is_null() {
            subtype = 0;
        } else if !self.ZxNode_findFirstChildElement(uiElem.cast::<ZxNode>(), c!(b"numericEdit")).is_null() {
            subtype = 1;
        } else if !self.ZxNode_findFirstChildElement(uiElem.cast::<ZxNode>(), c!(b"textEdit")).is_null() {
            subtype = 2;
        } else {
            return Ptr::null();
        }
        let mut formatElem: Ptr<ZxElement> = Ptr::null();
        let mut pictureElem: Ptr<ZxElement> = Ptr::null();
        let mut pictureChildNode: Ptr<ZxNode> = Ptr::null();
        formatElem = self.ZxNode_findFirstChildElement(elem.cast::<ZxNode>(), c!(b"format"));
        if formatElem.is_null() || {
            pictureElem = self.ZxNode_findFirstChildElement(formatElem.cast::<ZxNode>(), c!(b"picture"));
            pictureElem.is_null()
        } || {
            pictureChildNode = self.ZxNode_getFirstChild_virtual(pictureElem.cast::<ZxNode>());
            pictureChildNode.is_null()
        } || self.ZxNode_isCharData_virtual(pictureChildNode) == 0 {
            return Ptr::null();
        }
        let value = self.ZxCharData_getData(pictureChildNode.cast::<ZxCharData>());
        let format: Ptr<GString> = self.GString_copy(value);
        self.XFAFieldPictureInfo_new(subtype, format)
    }

    fn XFAScanner_getFieldBarcodeInfo(&mut self, this: Ptr<XFAScanner>, elem: Ptr<ZxElement>) -> Ptr<XFAFieldBarcodeInfo> {
        let mut uiElem: Ptr<ZxElement> = Ptr::null();
        let mut barcodeElem: Ptr<ZxElement> = Ptr::null();
        uiElem = self.ZxNode_findFirstChildElement(elem.cast::<ZxNode>(), c!(b"ui"));
        if uiElem.is_null() || {
            barcodeElem = self.ZxNode_findFirstChildElement(uiElem.cast::<ZxNode>(), c!(b"barcode"));
            barcodeElem.is_null()
        } {
            return Ptr::null();
        }
        let mut attr: Ptr<ZxAttr> = Ptr::null();
        attr = self.ZxElement_findAttr(barcodeElem, c!(b"type"));
        if attr.is_null() {
            return Ptr::null();
        }
        let value = self.ZxAttr_getValue(attr);
        let barcodeType: Ptr<GString> = self.GString_copy(value);
        let mut wideNarrowRatio: f64 = 3.0;
        attr = self.ZxElement_findAttr(barcodeElem, c!(b"wideNarrowRatio"));
        if !attr.is_null() {
            let value_2 = self.ZxAttr_getValue(attr);
            let s: Ptr<i8> = self.GString_getCString(value_2);
            let colon: Ptr<i8> = self.external.c.memory.strchr(s, b':' as i32);
            if !colon.is_null() {
                let numStr: Ptr<GString> = self.GString_new_3(s, colon.since(s) as i32);
                let value_3 = self.GString_getCString(numStr);
                let num: f64 = self.external.c.memory.atof(value_3);
                self.GString_delete(numStr);
                let den: f64 = self.external.c.memory.atof(colon.at(1));
                if den == 0.0 {
                    wideNarrowRatio = num;
                } else {
                    wideNarrowRatio = num / den;
                }
            } else {
                wideNarrowRatio = self.external.c.memory.atof(s);
            }
        }
        let mut moduleWidth: f64 = 0.25 / 25.399999999999999 * 72.0;
        attr = self.ZxElement_findAttr(barcodeElem, c!(b"moduleWidth"));
        if !attr.is_null() {
            let value_4 = self.ZxAttr_getValue(attr);
            moduleWidth = self.XFAScanner_getMeasurement(this, value_4);
        }
        let mut moduleHeight: f64 = 5.0 / 25.399999999999999 * 72.0;
        attr = self.ZxElement_findAttr(barcodeElem, c!(b"moduleHeight"));
        if !attr.is_null() {
            let value_5 = self.ZxAttr_getValue(attr);
            moduleHeight = self.XFAScanner_getMeasurement(this, value_5);
        }
        let mut dataLength: i32 = 0;
        attr = self.ZxElement_findAttr(barcodeElem, c!(b"dataLength"));
        if !attr.is_null() {
            let value_6 = self.ZxAttr_getValue(attr);
            let value_7 = self.GString_getCString(value_6);
            dataLength = self.external.c.memory.atoi(value_7);
        }
        let mut errorCorrectionLevel: i32 = 0;
        attr = self.ZxElement_findAttr(barcodeElem, c!(b"errorCorrectionLevel"));
        if !attr.is_null() {
            let value_8 = self.ZxAttr_getValue(attr);
            let value_9 = self.GString_getCString(value_8);
            errorCorrectionLevel = self.external.c.memory.atoi(value_9);
        }
        let mut textLocation: Ptr<GString> = Ptr::null();
        attr = self.ZxElement_findAttr(barcodeElem, c!(b"textLocation"));
        if !attr.is_null() {
            let value_10 = self.ZxAttr_getValue(attr);
            textLocation = self.GString_copy(value_10);
        } else {
            textLocation = self.GString_new_2(c!(b"below"));
        }
        self.XFAFieldBarcodeInfo_new(barcodeType, wideNarrowRatio, moduleWidth, moduleHeight, dataLength, errorCorrectionLevel, textLocation)
    }

    fn XFAField_new(&mut self, nameA: Ptr<GString>, fullNameA: Ptr<GString>, valueA: Ptr<GString>, layoutInfoA: Ptr<XFAFieldLayoutInfo>, pictureInfoA: Ptr<XFAFieldPictureInfo>, barcodeInfoA: Ptr<XFAFieldBarcodeInfo>) -> Ptr<XFAField> {
        let made: Ptr<XFAField> = self.external.c.memory.malloc(48).cast::<XFAField>();
        self.XFAField_init(made, nameA, fullNameA, valueA, layoutInfoA, pictureInfoA, barcodeInfoA);
        made
    }

    fn ZxElement_isElement(&mut self, this: Ptr<ZxElement>) -> u8 {
        1
    }

    fn XFAScanner_getDatasetsValue(&mut self, this: Ptr<XFAScanner>, partName: Ptr<i8>, elem: Ptr<ZxElement>) -> Ptr<GString> {
        if elem.is_null() {
            return Ptr::null();
        }
        let mut p: Ptr<i8> = self.external.c.memory.strchr(partName, b'[' as i32);
        if p.is_null() {
            return Ptr::null();
        }
        let partLen: i32 = p.since(partName) as i32;
        let idx: i32 = self.external.c.memory.atoi(p.at(1));
        p = self.external.c.memory.strchr(p.at(1), b'.' as i32);
        if !p.is_null() {
            p = p.at(1);
        }
        let mut curIdx: i32 = 0;
        let mut node: Ptr<ZxNode> = self.ZxNode_getFirstChild_virtual(elem.cast::<ZxNode>());
        'repeat: while !node.is_null() {
            'step: {
                if self.ZxNode_isElement_virtual(node) == 0 {
                    break 'step;
                }
                let nodeName: Ptr<GString> = self.ZxElement_getType(node.cast::<ZxElement>());
                if self.GString_getLength(nodeName) != partLen || {
                    let value = self.GString_getCString(nodeName);
                    self.external.c.memory.strncmp(value, partName, partLen as u64) != 0
                } {
                    break 'step;
                }
                if curIdx != idx {
                    curIdx += 1;
                    break 'step;
                }
                if !p.is_null() {
                    let val: Ptr<GString> = self.XFAScanner_getDatasetsValue(this, p, node.cast::<ZxElement>());
                    if !val.is_null() {
                        return val;
                    }
                    break 'repeat;
                } else {
                    let child: Ptr<ZxNode> = self.ZxNode_getFirstChild_virtual(node.cast::<ZxElement>().cast::<ZxNode>());
                    if child.is_null() || self.ZxNode_isCharData_virtual(child) == 0 {
                        return Ptr::null();
                    }
                    return self.ZxCharData_getData(child.cast::<ZxCharData>());
                }
            }
            node = self.ZxNode_getNextChild_virtual(node);
        }
        if !p.is_null() {
            return self.XFAScanner_getDatasetsValue(this, p, elem);
        }
        Ptr::null()
    }

    fn XFAFieldLayoutInfo_new(&mut self, hAlignA: u32, vAlignA: u32) -> Ptr<XFAFieldLayoutInfo> {
        let made: Ptr<XFAFieldLayoutInfo> = self.external.c.memory.malloc(8).cast::<XFAFieldLayoutInfo>();
        self.XFAFieldLayoutInfo_init(made, hAlignA, vAlignA);
        made
    }

    fn XFAFieldPictureInfo_new(&mut self, subtypeA: u32, formatA: Ptr<GString>) -> Ptr<XFAFieldPictureInfo> {
        let made: Ptr<XFAFieldPictureInfo> = self.external.c.memory.malloc(16).cast::<XFAFieldPictureInfo>();
        self.XFAFieldPictureInfo_init(made, subtypeA, formatA);
        made
    }

    fn XFAScanner_getMeasurement(&mut self, this: Ptr<XFAScanner>, s: Ptr<GString>) -> f64 {
        let mut i: i32 = 0;
        let mut neg: i32 = 0;
        if i < self.GString_getLength(s) && self.GString_getChar(s, i) as i32 == b'+' as i32 {
            i += 1;
        } else if i < self.GString_getLength(s) && self.GString_getChar(s, i) as i32 == b'-' as i32 {
            neg = 1;
            i += 1;
        }
        let mut val: f64 = 0.0;
        while i < self.GString_getLength(s) && self.GString_getChar(s, i) as i32 >= b'0' as i32 && (self.GString_getChar(s, i) as i32) <= b'9' as i32 {
            val = val * 10.0 + self.GString_getChar(s, i) as i32 as f64 - 48.0;
            i += 1;
        }
        if i < self.GString_getLength(s) && self.GString_getChar(s, i) as i32 == b'.' as i32 {
            i += 1;
            let mut mul: f64 = 0.10000000000000001;
            while i < self.GString_getLength(s) && self.GString_getChar(s, i) as i32 >= b'0' as i32 && (self.GString_getChar(s, i) as i32) <= b'9' as i32 {
                let value = mul * (self.GString_getChar(s, i) as i32 - b'0' as i32) as f64;
                val += value;
                mul *= 0.10000000000000001;
                i += 1;
            }
        }
        if neg != 0 {
            val = -val;
        }
        if i + 1 < self.GString_getLength(s) {
            if self.GString_getChar(s, i) as i32 == b'i' as i32 && self.GString_getChar(s, i + 1) as i32 == b'n' as i32 {
                val *= 72.0;
            } else if self.GString_getChar(s, i) as i32 == b'p' as i32 && self.GString_getChar(s, i + 1) as i32 == b't' as i32 {

            } else if self.GString_getChar(s, i) as i32 == b'c' as i32 && self.GString_getChar(s, i + 1) as i32 == b'm' as i32 {
                val *= 72.0 / 2.54;
            } else if self.GString_getChar(s, i) as i32 == b'm' as i32 && self.GString_getChar(s, i + 1) as i32 == b'm' as i32 {
                val *= 72.0 / 25.399999999999999;
            } else {
                val *= 72.0;
            }
        } else {
            val *= 72.0;
        }
        val
    }

    fn XFAFieldBarcodeInfo_new(&mut self, barcodeTypeA: Ptr<GString>, wideNarrowRatioA: f64, moduleWidthA: f64, moduleHeightA: f64, dataLengthA: i32, errorCorrectionLevelA: i32, textLocationA: Ptr<GString>) -> Ptr<XFAFieldBarcodeInfo> {
        let made: Ptr<XFAFieldBarcodeInfo> = self.external.c.memory.malloc(48).cast::<XFAFieldBarcodeInfo>();
        self.XFAFieldBarcodeInfo_init(made, barcodeTypeA, wideNarrowRatioA, moduleWidthA, moduleHeightA, dataLengthA, errorCorrectionLevelA, textLocationA);
        made
    }

    fn XFAField_init(&mut self, this: Ptr<XFAField>, nameA: Ptr<GString>, fullNameA: Ptr<GString>, valueA: Ptr<GString>, layoutInfoA: Ptr<XFAFieldLayoutInfo>, pictureInfoA: Ptr<XFAFieldPictureInfo>, barcodeInfoA: Ptr<XFAFieldBarcodeInfo>) {
        self.external.c.memory.set(this.name(), nameA);
        self.external.c.memory.set(this.fullName(), fullNameA);
        self.external.c.memory.set(this.value(), valueA);
        self.external.c.memory.set(this.layoutInfo(), layoutInfoA);
        self.external.c.memory.set(this.pictureInfo(), pictureInfoA);
        self.external.c.memory.set(this.barcodeInfo(), barcodeInfoA);
    }

    pub(crate) fn ZxNode_delete(&mut self, object: Ptr<ZxNode>) {
        if !object.is_null() {
            self.ZxNode_drop_virtual(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    fn ZxNode_isXMLDecl(&mut self, this: Ptr<ZxNode>) -> u8 {
        0
    }

    fn ZxXMLDecl_isXMLDecl(&mut self, this: Ptr<ZxXMLDecl>) -> u8 {
        1
    }

    fn ZxNode_isDocTypeDecl(&mut self, this: Ptr<ZxNode>) -> u8 {
        0
    }

    fn ZxDocTypeDecl_isDocTypeDecl(&mut self, this: Ptr<ZxDocTypeDecl>) -> u8 {
        1
    }

    pub(crate) fn ZxAttr_delete(&mut self, object: Ptr<ZxAttr>) {
        if !object.is_null() {
            self.ZxAttr_drop(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    pub(crate) fn ZxAttr_getName(&mut self, this: Ptr<ZxAttr>) -> Ptr<GString> {
        self.external.c.memory.get(this.name())
    }

    pub(crate) fn ZxElement_getType(&mut self, this: Ptr<ZxElement>) -> Ptr<GString> {
        self.external.c.memory.get(this.type_())
    }

    pub(crate) fn XFAFieldPictureInfo_drop(&mut self, this: Ptr<XFAFieldPictureInfo>) {
        self.GString_delete(self.external.c.memory.get(this.format()));
    }

    pub(crate) fn XFAFieldBarcodeInfo_drop(&mut self, this: Ptr<XFAFieldBarcodeInfo>) {
        self.GString_delete(self.external.c.memory.get(this.barcodeType()));
        self.GString_delete(self.external.c.memory.get(this.textLocation()));
    }

    fn XFAFieldLayoutInfo_init(&mut self, this: Ptr<XFAFieldLayoutInfo>, hAlignA: u32, vAlignA: u32) {
        self.external.c.memory.set(this.hAlign(), hAlignA);
        self.external.c.memory.set(this.vAlign(), vAlignA);
    }

    fn XFAFieldPictureInfo_init(&mut self, this: Ptr<XFAFieldPictureInfo>, subtypeA: u32, formatA: Ptr<GString>) {
        self.external.c.memory.set(this.subtype(), subtypeA);
        self.external.c.memory.set(this.format(), formatA);
    }

    fn XFAFieldBarcodeInfo_init(&mut self, this: Ptr<XFAFieldBarcodeInfo>, barcodeTypeA: Ptr<GString>, wideNarrowRatioA: f64, moduleWidthA: f64, moduleHeightA: f64, dataLengthA: i32, errorCorrectionLevelA: i32, textLocationA: Ptr<GString>) {
        self.external.c.memory.set(this.barcodeType(), barcodeTypeA);
        self.external.c.memory.set(this.wideNarrowRatio(), wideNarrowRatioA);
        self.external.c.memory.set(this.moduleWidth(), moduleWidthA);
        self.external.c.memory.set(this.moduleHeight(), moduleHeightA);
        self.external.c.memory.set(this.dataLength(), dataLengthA);
        self.external.c.memory.set(this.errorCorrectionLevel(), errorCorrectionLevelA);
        self.external.c.memory.set(this.textLocation(), textLocationA);
    }

    fn ZxCharData_isCharData(&mut self, this: Ptr<ZxCharData>) -> u8 {
        1
    }

    pub(crate) fn ZxNode_isElement_2_virtual(&mut self, this: Ptr<ZxNode>, a1: Ptr<i8>) -> u8 {
        match self.external.c.memory.get(this.class()) {
            98 | 99 | 100 | 101 | 102 | 103 | 104 => {
                return self.ZxNode_isElement_2(this, a1);
            }
            72 => {
                return self.ZxElement_isElement_2(this.cast::<ZxElement>(), a1);
            }
            _ => {}
        }
        unreachable!("C gives this no value")
    }

    fn ZxNode_getFirstChild_virtual(&mut self, this: Ptr<ZxNode>) -> Ptr<ZxNode> {
        match self.external.c.memory.get(this.class()) {
            72 | 98 | 99 | 100 | 101 | 102 | 103 | 104 => {
                return self.ZxNode_getFirstChild(this);
            }
            _ => {}
        }
        unreachable!("C gives this no value")
    }

    fn ZxNode_getNextChild_virtual(&mut self, this: Ptr<ZxNode>) -> Ptr<ZxNode> {
        match self.external.c.memory.get(this.class()) {
            72 | 98 | 99 | 100 | 101 | 102 | 103 | 104 => {
                return self.ZxNode_getNextChild(this);
            }
            _ => {}
        }
        unreachable!("C gives this no value")
    }

    pub(crate) fn ZxNode_isElement_virtual(&mut self, this: Ptr<ZxNode>) -> u8 {
        match self.external.c.memory.get(this.class()) {
            98 | 99 | 100 | 101 | 102 | 103 | 104 => {
                return self.ZxNode_isElement(this);
            }
            72 => {
                return self.ZxElement_isElement(this.cast::<ZxElement>());
            }
            _ => {}
        }
        unreachable!("C gives this no value")
    }

    fn ZxNode_drop_virtual(&mut self, this: Ptr<ZxNode>) {
        match self.external.c.memory.get(this.class()) {
            101 => {
                self.ZxDoc_drop(this.cast::<ZxDoc>());
            }
            100 => {
                self.ZxNode_drop(this);
            }
            99 => {
                self.ZxXMLDecl_drop(this.cast::<ZxXMLDecl>());
            }
            98 => {
                self.ZxDocTypeDecl_drop(this.cast::<ZxDocTypeDecl>());
            }
            72 => {
                self.ZxElement_drop(this.cast::<ZxElement>());
            }
            102 => {
                self.ZxComment_drop(this.cast::<ZxComment>());
            }
            103 => {
                self.ZxPI_drop(this.cast::<ZxPI>());
            }
            104 => {
                self.ZxCharData_drop(this.cast::<ZxCharData>());
            }
            _ => {}
        }
    }

    fn ZxNode_isCharData_virtual(&mut self, this: Ptr<ZxNode>) -> u8 {
        match self.external.c.memory.get(this.class()) {
            72 | 98 | 99 | 100 | 101 | 102 | 103 => {
                return self.ZxNode_isCharData(this);
            }
            104 => {
                return self.ZxCharData_isCharData(this.cast::<ZxCharData>());
            }
            _ => {}
        }
        unreachable!("C gives this no value")
    }

    pub(crate) fn ZxNode_addChild_virtual(&mut self, this: Ptr<ZxNode>, a1: Ptr<ZxNode>) {
        match self.external.c.memory.get(this.class()) {
            101 => {
                self.ZxDoc_addChild(this.cast::<ZxDoc>(), a1);
            }
            72 | 98 | 99 | 100 | 102 | 103 | 104 => {
                self.ZxNode_addChild(this, a1);
            }
            _ => {}
        }
    }

    pub(crate) fn ZxNode_isXMLDecl_virtual(&mut self, this: Ptr<ZxNode>) -> u8 {
        match self.external.c.memory.get(this.class()) {
            72 | 98 | 100 | 101 | 102 | 103 | 104 => {
                return self.ZxNode_isXMLDecl(this);
            }
            99 => {
                return self.ZxXMLDecl_isXMLDecl(this.cast::<ZxXMLDecl>());
            }
            _ => {}
        }
        unreachable!("C gives this no value")
    }

    pub(crate) fn ZxNode_isDocTypeDecl_virtual(&mut self, this: Ptr<ZxNode>) -> u8 {
        match self.external.c.memory.get(this.class()) {
            72 | 99 | 100 | 101 | 102 | 103 | 104 => {
                return self.ZxNode_isDocTypeDecl(this);
            }
            98 => {
                return self.ZxDocTypeDecl_isDocTypeDecl(this.cast::<ZxDocTypeDecl>());
            }
            _ => {}
        }
        unreachable!("C gives this no value")
    }
}
