This change file makes \TeX\ read file names and look for files as TeX Live
does. It comes after tex.ch. The rules for names, for quoting them and for
names in braces are the ones of TeX Live's tex.ch, and so is much of the
code.

Files are found by |find_input|, |find_font| and |find_format|, which
external.ch declares.

A slash ends the area, and the extension begins at the last dot. Quotes around
a name, or around a part of it, keep the spaces in it; they are not part of
the name.

@x
@!area_delimiter:pool_pointer; {the most recent `\.>' or `\.:', if any}
@!ext_delimiter:pool_pointer; {the relevant `\..', if any}
@y
@!area_delimiter:pool_pointer; {the most recent `\./', if any}
@!ext_delimiter:pool_pointer; {the most recent `\..', if any}
@!quoted_filename:boolean; {are we between quotes?}
@!stop_at_space:boolean; {does a space end the name?}
@z

@x
begin area_delimiter:=0; ext_delimiter:=0;
end;
@y
begin area_delimiter:=0; ext_delimiter:=0; quoted_filename:=false;
end;
@z

@x
begin if c=" " then more_name:=false
else  begin str_room(1); append_char(c); {contribute |c| to the current string}
  if (c=">")or(c=":") then
@y
begin if (c=" ")and stop_at_space and(not quoted_filename) then
  more_name:=false
else if c="""" then
  begin quoted_filename:=not quoted_filename; more_name:=true;
  end
else  begin str_room(1); append_char(c); {contribute |c| to the current string}
  if c="/" then
@z

@x
  else if (c=".")and(ext_delimiter=0) then ext_delimiter:=cur_length;
@y
  else if c="." then ext_delimiter:=cur_length;
@z

A part of the name that has a space in it is kept with quotes around it, so
that `\.{\\jobname}' can be given to \.{\\input} again.

@x
@p procedure end_name;
begin if str_ptr+3>max_strings then
  overflow("number of strings",max_strings-init_str_ptr);
@:TeX capacity exceeded number of strings}{\quad number of strings@>
@y
@p procedure quote_part(@!s,@!t:pool_pointer);
  {put quotes around |str_pool[s..t-1]| if there is a space in it}
var j:pool_pointer; {index into |str_pool|}
@!must_quote:boolean; {is there a space?}
begin must_quote:=false;
for j:=s to t-1 do if str_pool[j]=si(" ") then must_quote:=true;
if must_quote then
  begin for j:=pool_ptr-1 downto t do str_pool[j+2]:=str_pool[j];
  str_pool[t+1]:=si("""");
  for j:=t-1 downto s do str_pool[j+1]:=str_pool[j];
  str_pool[s]:=si(""""); pool_ptr:=pool_ptr+2;
  if s<str_start[str_ptr]+area_delimiter then area_delimiter:=area_delimiter+2;
  if (ext_delimiter<>0)and(s<str_start[str_ptr]+ext_delimiter-1) then
    ext_delimiter:=ext_delimiter+2;
  end;
end;
@#
procedure end_name;
begin if str_ptr+3>max_strings then
  overflow("number of strings",max_strings-init_str_ptr);
@:TeX capacity exceeded number of strings}{\quad number of strings@>
str_room(6); {room for three pairs of quotes}
if area_delimiter<>0 then
  quote_part(str_start[str_ptr],str_start[str_ptr]+area_delimiter);
if ext_delimiter=0 then
  quote_part(str_start[str_ptr]+area_delimiter,pool_ptr)
else  begin quote_part(str_start[str_ptr]+area_delimiter,
    str_start[str_ptr]+ext_delimiter-1);
  quote_part(str_start[str_ptr]+ext_delimiter-1,pool_ptr);
  end;
@z

The name is printed with one pair of quotes around it all if there is a space
anywhere.

@x
procedure print_file_name(@!n,@!a,@!e:integer);
begin slow_print(a); slow_print(n); slow_print(e);
end;
@y
function has_space(@!s:integer):boolean; {is there a space in string |s|?}
var j:pool_pointer; {index into |str_pool|}
begin has_space:=false;
if s<>0 then for j:=str_start[s] to str_start[s+1]-1 do
  if str_pool[j]=si(" ") then has_space:=true;
end;
@#
procedure print_unquoted(@!s:integer); {print string |s| without its quotes}
var j:pool_pointer; {index into |str_pool|}
begin if s<>0 then for j:=str_start[s] to str_start[s+1]-1 do
  if str_pool[j]<>si("""") then print(so(str_pool[j]));
end;
@#
procedure print_file_name(@!n,@!a,@!e:integer);
var must_quote:boolean; {is there a space in the name?}
begin must_quote:=has_space(a) or has_space(n) or has_space(e);
if must_quote then print_char("""");
print_unquoted(a); print_unquoted(n); print_unquoted(e);
if must_quote then print_char("""");
end;
@z

@x
@d append_to_name(#)==begin c:=#; incr(k);
  if k<=file_name_size then name_of_file[k]:=xchr[c];
  end
@y
@d append_to_name(#)==begin c:=#;
  if c<>"""" then
    begin incr(k); if k<=file_name_size then name_of_file[k]:=xchr[c];
    end;
  end
@z

The directories of format files are the business of |find_format|, so there is
no area in the name of the default format.

@x
@d format_default_length=20 {length of the |TEX_format_default| string}
@d format_area_length=11 {length of its area part}
@y
@d format_default_length=9 {length of the |TEX_format_default| string}
@z

@x
TEX_format_default:='TeXformats:plain.fmt';
@y
TEX_format_default:='plain.fmt'; stop_at_space:=true;
@z

@x
  pack_buffered_name(0,loc,j-1); {try first without the system file area}
  if w_open_in(fmt_file) then goto found;
  pack_buffered_name(format_area_length,loc,j-1);
    {now try the system format file area}
  if w_open_in(fmt_file) then goto found;
@y
  pack_buffered_name(0,loc,j-1);
  if find_format then if w_open_in(fmt_file) then goto found;
@z

@x
if not w_open_in(fmt_file) then
  begin wake_up_terminal;
@y
if find_format then if w_open_in(fmt_file) then goto found;
  begin wake_up_terminal;
@z

`\.{\\input}' and `\.{\\openin}' take a name in braces, which can have spaces
in it, and a name ends where the line ends.

@x
@p procedure scan_file_name;
label done;
begin name_in_progress:=true; begin_name;
@<Get the next non-blank non-call...@>;
loop@+begin if (cur_cmd>other_char)or(cur_chr>255) then {not a character}
    begin back_input; goto done;
    end;
  if not more_name(cur_chr) then goto done;
  get_x_token;
  end;
done: end_name; name_in_progress:=false;
end;
@y
@p procedure scan_braced_name; {read the characters of a name in braces}
var old_setting:0..max_selector; {holds |selector| setting}
@!save_scanner_status:small_number; {|scanner_status| upon entry}
@!save_def_ref:pointer; {|def_ref| upon entry, which \.{\\message} may be using}
@!save_cur_cs:pointer; {|cur_cs| upon entry}
@!p:pointer; {the head of the token list, not used}
@!s:str_number; {the name as a string}
@!i:pool_pointer; {index into |str_pool|}
@!b:boolean; {|more_name| has nothing to say here}
begin save_scanner_status:=scanner_status; save_def_ref:=def_ref;
save_cur_cs:=cur_cs;
cur_cs:=warning_index; {for a runaway error}
p:=scan_toks(false,true);
old_setting:=selector; selector:=new_string;
show_token_list(link(def_ref),null,pool_size-pool_ptr);
selector:=old_setting; s:=make_string;
delete_token_ref(def_ref); def_ref:=save_def_ref; cur_cs:=save_cur_cs;
scanner_status:=save_scanner_status;
stop_at_space:=false; begin_name;
for i:=str_start[s] to str_start[s+1]-1 do b:=more_name(so(str_pool[i]));
stop_at_space:=true;
end;
@#
procedure scan_file_name;
label done;
var save_warning_index:pointer; {|warning_index| upon entry}
begin name_in_progress:=true;
save_warning_index:=warning_index; warning_index:=cur_cs;
@<Get the next non-blank non-call...@>;
back_input;
if cur_cmd=left_brace then scan_braced_name
else  begin begin_name;
  @<Get the next non-blank non-call...@>;
  loop@+begin if (cur_cmd>other_char)or(cur_chr>255) then {not a character}
      begin back_input; goto done;
      end;
    if (cur_chr=" ")and(state<>token_list)and(loc>limit) then goto done;
    if not more_name(cur_chr) then goto done;
    get_x_token;
    end;
  end;
done: end_name; name_in_progress:=false; warning_index:=save_warning_index;
end;
@z

A file that is asked for need not have an extension. When it is not found, an
empty answer stands for the same name again.

@x
var k:0..buf_size; {index into |buffer|}
begin if interaction=scroll_mode then wake_up_terminal;
if s="input file name" then print_err("I can't find file `")
@y
var k:0..buf_size; {index into |buffer|}
@!saved_cur_name,@!saved_cur_ext,@!saved_cur_area:str_number;
  {the name that did not work}
begin if interaction=scroll_mode then wake_up_terminal;
if s="input file name" then print_err("I can't find file `")
@z

@x
if e=".tex" then show_context;
@y
if (e=".tex")or(e="") then show_context;
print_ln; print("(Press Enter to retry, or Control-D to exit");
if e<>"" then
  begin print("; default file extension is `"); print(e); print("'");
  end;
print(")"); print_ln;
@z

@x
clear_terminal; prompt_input(": "); @<Scan file name in the buffer@>;
if cur_ext="" then cur_ext:=e;
@y
saved_cur_name:=cur_name; saved_cur_ext:=cur_ext; saved_cur_area:=cur_area;
clear_terminal; prompt_input(": "); @<Scan file name in the buffer@>;
if (length(cur_name)=0)and(cur_ext="")and(cur_area="") then
  begin cur_name:=saved_cur_name; cur_ext:=saved_cur_ext;
  cur_area:=saved_cur_area;
  end
else if cur_ext="" then cur_ext:=e;
@z

|find_input| tries the name with `\.{.tex}' after it and the name as it is. The
name of the job is the name of the file that was found. The path is printed
with `\.{./}' before it if the file is in the current directory.

@x
@p procedure start_input; {\TeX\ will \.{\\input} something}
label done;
begin scan_file_name; {set |cur_name| to desired file name}
if cur_ext="" then cur_ext:=".tex";
pack_cur_name;
loop@+  begin begin_file_reading; {set up |cur_file| and new level of input}
  if a_open_in(cur_file) then goto done;
  if cur_area="" then
    begin pack_file_name(cur_name,TEX_area,cur_ext);
    if a_open_in(cur_file) then goto done;
    end;
  end_file_reading; {remove the level that didn't work}
  prompt_file_name("input file name",".tex");
  end;
done: name:=a_make_name_string(cur_file);
if job_name=0 then
@y
@p procedure start_input; {\TeX\ will \.{\\input} something}
label done;
var k:0..file_name_size; {index into |name_of_file|}
@!b:boolean; {|more_name| has nothing to say here}
@!l:integer; {length of the name as it is printed}
@!local:boolean; {is the file in the current directory?}
begin scan_file_name; {set |cur_name| to desired file name}
pack_cur_name;
loop@+  begin begin_file_reading; {set up |cur_file| and new level of input}
  if find_input then if a_open_in(cur_file) then goto done;
  end_file_reading; {remove the level that didn't work}
  prompt_file_name("input file name","");
  end;
done: name:=a_make_name_string(cur_file); local:=name_is_local;
stop_at_space:=false; begin_name;
for k:=1 to name_length do b:=more_name(xord[name_of_file[k]]);
stop_at_space:=true; end_name;
if job_name=0 then
@z

@x
if term_offset+length(name)>max_print_line-2 then print_ln
else if (term_offset>0)or(file_offset>0) then print_char(" ");
print_char("("); incr(open_parens); slow_print(name); update_terminal;
state:=new_line;
if name=str_ptr-1 then {conserve string pool space (but see note above)}
  begin flush_string; name:=cur_name;
  end;
@y
if local then l:=length(name)+2@+else l:=length(name);
if term_offset+l>max_print_line-2 then print_ln
else if (term_offset>0)or(file_offset>0) then print_char(" ");
print_char("("); incr(open_parens); if local then print("./");
slow_print(name); update_terminal;
state:=new_line;
@z

@x
if aire="" then pack_file_name(nom,TEX_font_area,".tfm")
else pack_file_name(nom,aire,".tfm");
if not b_open_in(tfm_file) then abort;
@y
pack_file_name(nom,aire,".tfm");
if not find_font then abort;
if not b_open_in(tfm_file) then abort;
@z

@x
  print_nl("Output written on "); slow_print(output_file_name);
@y
  print_nl("Output written on "); print_file_name(0,output_file_name,0);
@z

@x
  if cur_ext="" then cur_ext:=".tex";
  pack_cur_name;
  if a_open_in(read_file[n]) then read_open[n]:=just_open;
@y
  pack_cur_name;
  if find_input then
    if a_open_in(read_file[n]) then read_open[n]:=just_open;
@z

@x
    slow_print(log_name); print_char(".");
@y
    print_file_name(0,log_name,0); print_char(".");
@z
