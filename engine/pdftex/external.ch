The routines of \pdfTeX\ that TeX Live keeps in C.

pdftex.web calls them and web2c finds them in pdftexdir, in texmfmp.c and in
the libraries. Here each one is declared with its parameters, so that the
calls are checked, and marked `external': its body is TeX Live's C, translated
to Rust in rust/texlive_c, or in rust/programs/pdftex_externals.rs.

@x
@* \[2] The character set.
@y
@ Strings, files and the clock.

@p procedure escapestring(@!s:pool_pointer); external;
procedure escapename(@!s:pool_pointer); external;
procedure escapehex(@!s:pool_pointer); external;
procedure unescapehex(@!s:pool_pointer); external;
procedure getcreationdate; external;
procedure getfilemoddate(@!s:str_number); external;
procedure getfilesize(@!s:str_number); external;
procedure getfiledump(@!s:str_number;@!pos,@!len:integer); external;
procedure getmd5sum(@!s:str_number;@!is_file:boolean); external;
procedure matchstrings(@!s,@!t:str_number;@!subcount:integer;@!icase:boolean);
  external;
procedure getmatch(@!i:integer); external;
procedure init_start_time; external;
procedure seconds_and_micros(var @!s,@!m:integer); external;
function ext_xn_over_d(@!x,@!n,@!d:scaled):scaled; external;
procedure pdfassert(@!b:boolean); external;

@ The \.{PDF} file, its fonts and its images.

@p procedure write_pdf(@!a,@!b:integer); external;
procedure write_zip(@!finish:boolean); external;
procedure write_stream_length(@!len,@!at:longinteger); external;
procedure remove_pdffile; external;
procedure garbage_warning; external;
procedure libpdffinish; external;
procedure set_job_id(@!y,@!m,@!d,@!t:integer); external;
function get_resname_prefix:str_number; external;
procedure print_creation_date; external;
procedure print_mod_date; external;
procedure print_ID(@!s:str_number); external;
procedure print_ID_alt(@!t:integer); external;
procedure avl_put_obj(@!objnum,@!t:integer); external;
function avl_find_obj(@!t,@!i:integer;@!byname:boolean):integer; external;
@#
procedure pdf_init_map_file; external;
procedure pdfmapfile(@!t:integer); external;
procedure pdfmapline(@!t:integer); external;
procedure pdfmaplinesp; external;
function hasfmentry(@!f:internal_font_number):boolean; external;
function isscalable(@!f:internal_font_number):boolean; external;
function hasspacechar(@!f:internal_font_number):boolean; external;
procedure do_pdf_font(@!k:integer;@!f:internal_font_number); external;
procedure write_fontstuff; external;
function get_pk_char_width(@!f:internal_font_number;@!w:scaled):scaled;
  external;
procedure def_tounicode(@!glyph,@!unistr:str_number); external;
procedure dumptounicode; external;
procedure undumptounicode; external;
@#
procedure allocvffnts; external;
function new_vf_packet(@!f:internal_font_number):integer; external;
procedure storepacket(@!f:internal_font_number;@!c:integer;@!s:str_number);
  external;
procedure start_packet(@!f:internal_font_number;@!c:integer); external;
function packet_byte:eight_bits; external;
procedure push_packet_state; external;
procedure pop_packet_state; external;
@#
function read_image(@!s:str_number;@!page_num:integer;@!page_name:str_number;
  @!colorspace,@!pagebox,@!major,@!minor,@!inclusion_errorlevel:integer):
  integer; external;
procedure write_image(@!img:integer); external;
procedure delete_image(@!img:integer); external;
procedure update_image_procset(@!img:integer); external;
function check_image_b(@!procset:integer):boolean; external;
function check_image_c(@!procset:integer):boolean; external;
function check_image_i(@!procset:integer):boolean; external;
function image_width(@!img:integer):integer; external;
function image_height(@!img:integer):integer; external;
function image_x_res(@!img:integer):integer; external;
function image_y_res(@!img:integer):integer; external;
function image_pages(@!img:integer):integer; external;
function image_rotate(@!img:integer):integer; external;
function image_colordepth(@!img:integer):integer; external;
function epdf_orig_x(@!img:integer):integer; external;
function epdf_orig_y(@!img:integer):integer; external;
function is_pdf_image(@!img:integer):boolean; external;
function is_png_image(@!img:integer):boolean; external;
function get_image_group_ref(@!img:integer):integer; external;
procedure set_image_group_ref(@!img,@!value:integer); external;
procedure dumpimagemeta; external;
procedure undumpimagemeta(@!major,@!minor,@!inclusion_errorlevel:integer);
  external;
procedure flush_jbig2_page0_objects; external;
@#
function newcolorstack(@!s:integer;@!literal_mode:integer;
  @!page_start:boolean):integer; external;
function colorstackused:integer; external;
function colorstackset(@!colstack_no:integer;@!s:integer):integer; external;
function colorstackpush(@!colstack_no:integer;@!s:integer):integer; external;
function colorstackpop(@!colstack_no:integer):integer; external;
function colorstackcurrent(@!colstack_no:integer):integer; external;
function colorstackskippagestart(@!colstack_no:integer):integer; external;
procedure checkpdfsave(@!h,@!v:integer); external;
procedure checkpdfrestore(@!h,@!v:integer); external;
procedure pdfshipoutbegin(@!shipping_page:boolean); external;
procedure pdfshipoutend(@!shipping_page:boolean); external;
function pdfsetmatrix(@!s:pool_pointer;@!h,@!v:scaled):integer; external;
function matrixused:boolean; external;
procedure matrixtransformrect(@!llx,@!lly,@!urx,@!ury:scaled); external;
procedure matrixrecalculate(@!urx:scaled); external;
function getllx:scaled; external;
function getlly:scaled; external;
function geturx:scaled; external;
function getury:scaled; external;

@ These routines look for a file in the directories where TeX Live would look
for it. |name_of_file| is the name to look for; if there is such a file, it
becomes the path to it.

@<Glob...@>=
@!name_is_local:boolean; {was the file found in the current directory?}

@ @p function find_input:boolean; external; {a file for \.{\\input}}
function find_font:boolean; external; {a \.{TFM} file}
function find_format:boolean; external; {a format file}

@ And this one asks for the time: minutes since midnight, day, month and year.

@p procedure date_and_time(var @!t,@!d,@!m,@!y:integer); external;

@* \[2] The character set.
@z
