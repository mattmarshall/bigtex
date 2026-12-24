This change file comes after names.ch, in the \pdfTeX\ for everyday use. It
has two things that TeX Live sets for its \pdfTeX\ formats outside of the
program: the tab, the line feed, the vertical tab and the characters from 128
on are printed as they are and not as `\.{\^\^09}' and the like, which is what
cp227.tcx says, and the log file tells which files \.{\\openout} opens, which
is |log_openout| in texmf.cnf.

@x
  (k<" ")or(k>"~")
@y
  ((k<" ")and((k<@'11)or(k>@'13)))or(k=invalid_code)
@z

@x
procedure out_what(@!p:pointer);
var j:small_number; {write stream number}
@y
procedure out_what(@!p:pointer);
var j:small_number; {write stream number}
@!old_setting:0..max_selector; {holds print |selector|}
@z

@x
      while not a_open_out(write_file[j]) do
        prompt_file_name("output file name",".tex");
      write_open[j]:=true;
@y
      while not a_open_out(write_file[j]) do
        prompt_file_name("output file name",".tex");
      write_open[j]:=true;
      if log_opened then
        begin old_setting:=selector;
        if tracing_online<=0 then selector:=log_only
        else selector:=term_and_log;
        print_nl("\openout"); print_int(j); print(" = `");
        print_file_name(cur_name,cur_area,cur_ext); print("'.");
        print_nl(""); print_ln; selector:=old_setting;
        end;
@z
