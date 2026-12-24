This change file adapts Knuth's program to the Rust translation, for everyday
use, so that what it typesets can be compared with TeX Live's. It comes after
wide.ch, and real.ch comes after it.

TeX Live gathers the statistics that \.{\\tracingparagraphs},
\.{\\tracingpages}, \.{\\tracingrestores} and \.{\\tracingstats} ask for.

@x
@d stat==@{ {change this to `$\\{stat}\equiv\null$' when gathering
  usage statistics}
@y
@d stat==
@z
@x
@d tats==@t@>@} {change this to `$\\{tats}\equiv\null$' when gathering
  usage statistics}
@y
@d tats==
@z

The sizes are the ones that TeX Live 2023 reads from its texmf.cnf, where they
are set when \TeX\ starts. Here they are constants of the program, as Knuth
wrote it. Two of them show in the output: \TeX\ can only shorten the movement
commands that are still in its \.{DVI} buffer, and error messages are broken
at |error_line| and |half_error_line|.

@x
@!mem_max=30000; {greatest index in \TeX's internal |mem| array;
@y
@!mem_max=4999999; {greatest index in \TeX's internal |mem| array;
@z

@x
@!buf_size=500; {maximum number of characters simultaneously present in
@y
@!buf_size=200000; {maximum number of characters simultaneously present in
@z

@x
@!error_line=72; {width of context lines on terminal error messages}
@!half_error_line=42; {width of first lines of contexts in terminal
@y
@!error_line=79; {width of context lines on terminal error messages}
@!half_error_line=50; {width of first lines of contexts in terminal
@z

@x
@!stack_size=200; {maximum number of simultaneous input sources}
@!max_in_open=6; {maximum number of input files and error insertions that
@y
@!stack_size=10000; {maximum number of simultaneous input sources}
@!max_in_open=15; {maximum number of input files and error insertions that
@z

@x
@!font_max=75; {maximum internal font number; must not exceed |max_quarterword|
  and must be at most |font_base+256|}
@!font_mem_size=20000; {number of words of |font_info| for all fonts}
@!param_size=60; {maximum number of simultaneous macro parameters}
@!nest_size=40; {maximum number of semantic levels simultaneously active}
@!max_strings=3000; {maximum number of strings; must not exceed |max_halfword|}
@!string_vacancies=8000; {the minimum number of characters that should be
@y
@!font_max=9000; {maximum internal font number; must be at most
  |font_base+max_font_max|}
@!font_mem_size=8000000; {number of words of |font_info| for all fonts}
@!param_size=20000; {maximum number of simultaneous macro parameters}
@!nest_size=1000; {maximum number of semantic levels simultaneously active}
@!max_strings=500000; {maximum number of strings; must not exceed |max_halfword|}
@!string_vacancies=90000; {the minimum number of characters that should be
@z

@x
@!pool_size=32000; {maximum number of characters in strings, including all
@y
@!pool_size=6250000; {maximum number of characters in strings, including all
@z

@x
@!save_size=600; {space for saving values outside of current group; must be
@y
@!save_size=200000; {space for saving values outside of current group; must be
@z

@x
@!trie_size=8000; {space for hyphenation patterns; should be larger for
@y
@!trie_size=1100000; {space for hyphenation patterns; should be larger for
@z

@x
@!trie_op_size=500; {space for ``opcodes'' in the hyphenation patterns}
@!dvi_buf_size=800; {size of the output buffer; must be a multiple of 8}
@y
@!trie_op_size=35111; {space for ``opcodes'' in the hyphenation patterns}
@!dvi_buf_size=16384; {size of the output buffer; must be a multiple of 8}
@z

TeX Live puts no limit on the length of a file name. This is the longest path
that Linux allows. |pool_name| keeps its 40 characters: a string that is
assigned to a longer one is padded with spaces.

@x
@!file_name_size=40; {file names shouldn't be longer than this}
@y
@!file_name_size=4096; {file names shouldn't be longer than this}
@z

TeX Live has 5000000 words of main memory.

@x
@d mem_top==30000 {largest index in the |mem| array dumped by \.{INITEX};
@y
@d mem_top==4999999 {largest index in the |mem| array dumped by \.{INITEX};
@z

TeX Live has room for 15000 control sequences in its hash table and for
600000 more beyond it, which this program does not distinguish, and for 8191
hyphenation exceptions.

@x
@d hash_size=2100 {maximum number of control sequences; it should be at most
  about |(mem_max-mem_min)/10|}
@d hash_prime=1777 {a prime number equal to about 85\pct! of |hash_size|}
@d hyph_size=307 {another prime; the number of \.{\\hyphenation} exceptions}
@y
@d hash_size=615000 {maximum number of control sequences; it should be at most
  about |(mem_max-mem_min)/10|}
@d hash_prime=522757 {a prime number equal to about 85\pct! of |hash_size|}
@d hyph_size=8191 {another prime; the number of \.{\\hyphenation} exceptions}
@z

Every byte of a file is read as the character with its code, where Knuth reads
the ones outside of ASCII as |invalid_code|. The carriage return at the end of
a line that was written on Windows is dropped with the spaces there.

@x
for i:=0 to @'37 do xchr[i]:=' ';
for i:=@'177 to @'377 do xchr[i]:=' ';
@y
for i:=0 to @'37 do xchr[i]:=chr(i);
for i:=@'177 to @'377 do xchr[i]:=chr(i);
@z

@x
    if buffer[last-1]<>" " then last_nonblank:=last;
@y
    if (buffer[last-1]<>" ")and(buffer[last-1]<>carriage_return) then
      last_nonblank:=last;
@z

The date and the time are the real ones.

@x
begin sys_time:=12*60;
sys_day:=4; sys_month:=7; sys_year:=1776;  {self-evident truths}
@y
begin date_and_time(sys_time,sys_day,sys_month,sys_year);
@z
