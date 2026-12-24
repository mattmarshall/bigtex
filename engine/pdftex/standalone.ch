This change file lets pdftex.web be read without tex.ch.

pdftex.web is meant to be merged with tex.ch, the change file that adapts
\TeX\ to web2c, and uses things that only tex.ch defines. They are given
here, each as plainly as \TeX\ itself would have it.

@x
@* \[2] The character set.
@y
@ Eleven things that pdftex.h, the C header of \pdfTeX, gives as macros.

@p function get_lp_code(f: internal_font_number; c: integer): integer;
begin if pdf_font_lp_base[f]=0 then get_lp_code:=0
else get_lp_code:=pdf_mem[pdf_font_lp_base[f]+c];
end;
@#
function get_rp_code(f: internal_font_number; c: integer): integer;
begin if pdf_font_rp_base[f]=0 then get_rp_code:=0
else get_rp_code:=pdf_mem[pdf_font_rp_base[f]+c];
end;
@#
function get_ef_code(f: internal_font_number; c: integer): integer;
begin if pdf_font_ef_base[f]=0 then get_ef_code:=1000
else get_ef_code:=pdf_mem[pdf_font_ef_base[f]+c];
end;
@#
function get_kn_bs_code(f: internal_font_number; c: integer): integer;
begin if pdf_font_kn_bs_base[f]=0 then get_kn_bs_code:=0
else get_kn_bs_code:=pdf_mem[pdf_font_kn_bs_base[f]+c];
end;
@#
function get_st_bs_code(f: internal_font_number; c: integer): integer;
begin if pdf_font_st_bs_base[f]=0 then get_st_bs_code:=0
else get_st_bs_code:=pdf_mem[pdf_font_st_bs_base[f]+c];
end;
@#
function get_sh_bs_code(f: internal_font_number; c: integer): integer;
begin if pdf_font_sh_bs_base[f]=0 then get_sh_bs_code:=0
else get_sh_bs_code:=pdf_mem[pdf_font_sh_bs_base[f]+c];
end;
@#
function get_kn_bc_code(f: internal_font_number; c: integer): integer;
begin if pdf_font_kn_bc_base[f]=0 then get_kn_bc_code:=0
else get_kn_bc_code:=pdf_mem[pdf_font_kn_bc_base[f]+c];
end;
@#
function get_kn_ac_code(f: internal_font_number; c: integer): integer;
begin if pdf_font_kn_ac_base[f]=0 then get_kn_ac_code:=0
else get_kn_ac_code:=pdf_mem[pdf_font_kn_ac_base[f]+c];
end;
@#
function pdf_char_marked(f: internal_font_number; c: integer): boolean;
begin pdf_char_marked:=odd(pdf_char_used[f][c div 8] div two_to_the[c mod 8]);
end;
@#
procedure pdf_mark_char(f: internal_font_number; c: integer);
begin if not pdf_char_marked(f,c) then
  pdf_char_used[f][c div 8]:=pdf_char_used[f][c div 8]+two_to_the[c mod 8];
end;

@* \[2] The character set.
@z

@x
@!eight_bits=0..255; {unsigned one-byte quantity}
@y
@!eight_bits=0..255; {unsigned one-byte quantity}
@!longinteger=integer; {a position in the \.{PDF} file; web2c gives it 64 bits}
@z

@x
@d frozen_null_font=frozen_control_sequence+10
  {permanent `\.{\\nullfont}'}
@d frozen_primitive=frozen_control_sequence+11
  {permanent `\.{\\pdfprimitive}'}
@d prim_eqtb_base=frozen_primitive+1
@y
@d frozen_primitive=frozen_control_sequence+10
  {permanent `\.{\\pdfprimitive}'}
@d prim_eqtb_base=frozen_primitive+1
@d frozen_null_font=prim_eqtb_base+prim_size+1
  {permanent `\.{\\nullfont}'; the identifiers of the other fonts follow it,
  so the table of primitives has to come first}
@z

@x
    if shellenabledp then begin
      if restrictedshell then cur_val :=2
      else cur_val := 1;
    end
    else cur_val := 0;
@y
    cur_val := 0; {this \TeX\ runs no other programs}
@z

@x
@d char_info_end(#)==#].qqqq
@d char_info(#)==font_info[char_base[#]+char_info_end
@y
@d char_info_end(#)==#].qqqq
@d char_info(#)==font_info[char_base[#]+char_info_end
@d orig_char_info(#)==char_info(#) {tex.ch tells them apart for ML\TeX}
@z

@x
pdf_mem_size := inf_pdf_mem_size; {allocated size of |pdf_mem| array}
@y
pdf_mem_size := inf_pdf_mem_size; {allocated size of |pdf_mem| array}
@<Allocate the arrays of \pdfTeX@>;

@ \pdfTeX\ declares its tables as pointers and leaves it to tex.ch to give
them room. Here they get it once, with the sizes that tex.ch chooses, and the
tables that have an entry for every font get the starting values that tex.ch
gives them.

@<Allocate the arrays of \pdfTeX@>=
obj_tab:=xmalloc_array(obj_entry,inf_obj_tab_size); {will grow}
pdf_mem:=xmalloc_array(integer,inf_pdf_mem_size); {will grow}
dest_names:=xmalloc_array(dest_name_entry,inf_dest_names_size); {will grow}
pdf_op_buf:=xmalloc_array(eight_bits,pdf_op_buf_size);
pdf_os_buf:=xmalloc_array(eight_bits,inf_pdf_os_buf_size); {will grow}
pdf_os_objnum:=xmalloc_array(integer,pdf_os_max_objs);
pdf_os_objoff:=xmalloc_array(integer,pdf_os_max_objs);
pdf_char_used:=xmalloc_array(char_used_array,font_max);
pdf_font_size:=xmalloc_array(scaled,font_max);
pdf_font_num:=xmalloc_array(integer,font_max);
pdf_font_map:=xmalloc_array(fm_entry_ptr,font_max);
pdf_font_type:=xmalloc_array(eight_bits,font_max);
pdf_font_attr:=xmalloc_array(str_number,font_max);
pdf_font_blink:=xmalloc_array(internal_font_number,font_max);
pdf_font_elink:=xmalloc_array(internal_font_number,font_max);
pdf_font_has_space_char:=xmalloc_array(boolean,font_max);
pdf_font_stretch:=xmalloc_array(integer,font_max);
pdf_font_shrink:=xmalloc_array(integer,font_max);
pdf_font_step:=xmalloc_array(integer,font_max);
pdf_font_expand_ratio:=xmalloc_array(integer,font_max);
pdf_font_auto_expand:=xmalloc_array(boolean,font_max);
pdf_font_lp_base:=xmalloc_array(integer,font_max);
pdf_font_rp_base:=xmalloc_array(integer,font_max);
pdf_font_ef_base:=xmalloc_array(integer,font_max);
pdf_font_kn_bs_base:=xmalloc_array(integer,font_max);
pdf_font_st_bs_base:=xmalloc_array(integer,font_max);
pdf_font_sh_bs_base:=xmalloc_array(integer,font_max);
pdf_font_kn_bc_base:=xmalloc_array(integer,font_max);
pdf_font_kn_ac_base:=xmalloc_array(integer,font_max);
vf_packet_base:=xmalloc_array(integer,font_max);
vf_default_font:=xmalloc_array(internal_font_number,font_max);
vf_local_font_num:=xmalloc_array(internal_font_number,font_max);
vf_e_fnts:=xmalloc_array(integer,font_max);
vf_i_fnts:=xmalloc_array(internal_font_number,font_max);
pdf_font_nobuiltin_tounicode:=xmalloc_array(boolean,font_max);
for k:=font_base to font_max do
  begin for i:=0 to 31 do pdf_char_used[k,i]:=0;
  pdf_font_size[k]:=0;
  pdf_font_num[k]:=0;
  pdf_font_map[k]:=0;
  pdf_font_type[k]:=new_font_type;
  pdf_font_attr[k]:="";
  pdf_font_blink[k]:=null_font;
  pdf_font_elink[k]:=null_font;
  pdf_font_has_space_char[k]:=false;
  pdf_font_stretch[k]:=null_font;
  pdf_font_shrink[k]:=null_font;
  pdf_font_step[k]:=0;
  pdf_font_expand_ratio[k]:=0;
  pdf_font_auto_expand[k]:=false;
  pdf_font_lp_base[k]:=0;
  pdf_font_rp_base[k]:=0;
  pdf_font_ef_base[k]:=0;
  pdf_font_kn_bs_base[k]:=0;
  pdf_font_st_bs_base[k]:=0;
  pdf_font_sh_bs_base[k]:=0;
  pdf_font_kn_bc_base[k]:=0;
  pdf_font_kn_ac_base[k]:=0;
  pdf_font_nobuiltin_tounicode[k]:=false;
  end;
@z

@x
        a := 0.2 * pdf_mem_size;
@y
        a := pdf_mem_size div 5;
@z

@x
        a := 0.2 * pdf_os_buf_size;
@y
        a := pdf_os_buf_size div 5;
@z

@x
        a := 0.2 * dest_names_size;
@y
        a := dest_names_size div 5;
@z

@x
        a := 0.2 * obj_tab_size;
@y
        a := obj_tab_size div 5;
@z

@x
fm_entry_ptr = ^integer;
@y
fm_entry_ptr = integer; {an entry of the font map, which the back end keeps}
@z

@x
    i := getc(vf_file);
    if i < 0 then
        pdf_error("vf", "unexpected EOF or error");
    vf_byte := i;
@y
    if eof(vf_file) then
        pdf_error("vf", "unexpected EOF or error");
    i := vf_file^; get(vf_file);
    vf_byte := i;
@z

@x
if not vf_b_open_in(vf_file) then
@y
if not (find_font and b_open_in(vf_file)) then
@z

@x
        if not tex_b_openin(f) then begin
@y
        if not (find_input and b_open_in(f)) then begin
@z

@x
                pdf_out(getc(f));
@y
                begin pdf_out(f^); get(f);
                end;
@z

The mode is for making fonts that are missing, which kpathsea does and this
program does not.

@x
if pdf_pk_mode <> null then begin
    kpse_init_prog('PDFTEX', fixed_pk_resolution,
                   make_cstring(tokens_to_string(pdf_pk_mode)), nil);
    flush_string;
end else
    kpse_init_prog('PDFTEX', fixed_pk_resolution, nil, nil);
kpse_set_program_enabled (kpse_pk_format, 1, kpse_src_compile);
@y
@z

@x
                pdfassert(0);
@y
                pdfassert(false);
@z

@x
pdf_init_map_file('pdftex.map');
@y
pdf_init_map_file; {its name is \.{pdftex.map}}
@z
