This change file makes the INIMF that Knuth's TRAP test needs. The values are
the ones that "A torture test for METAFONT" (trapman.tex) asks for. The test
also needs the debugging and the statistics code, which are comments in the
distributed program.

@x
@d debug==@{ {change this to `$\\{debug}\equiv\null$' when debugging}
@d gubed==@t@>@} {change this to `$\\{gubed}\equiv\null$' when debugging}
@y
@d debug==
@d gubed==
@z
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
@x
@!mem_max=30000; {greatest index in \MF's internal |mem| array;
@y
@!mem_max=3000; {greatest index in \MF's internal |mem| array;
@z
@x
@!error_line=72; {width of context lines on terminal error messages}
@!half_error_line=42; {width of first lines of contexts in terminal
@y
@!error_line=64; {width of context lines on terminal error messages}
@!half_error_line=32; {width of first lines of contexts in terminal
@z
@x
@!max_print_line=79; {width of longest text lines output; should be at least 60}
@!screen_width=768; {number of pixels in each row of screen display}
@!screen_depth=1024; {number of pixels in each column of screen display}
@y
@!max_print_line=72; {width of longest text lines output; should be at least 60}
@!screen_width=100; {number of pixels in each row of screen display}
@!screen_depth=200; {number of pixels in each column of screen display}
@z
@x
@!gf_buf_size=800; {size of the output buffer, must be a multiple of 8}
@y
@!gf_buf_size=8; {size of the output buffer, must be a multiple of 8}
@z
@x
@d mem_top==30000 {largest index in the |mem| array dumped by \.{INIMF};
@y
@d mem_top==3000 {largest index in the |mem| array dumped by \.{INIMF};
@z
@x Screen routines:
begin init_screen:=false;
@y
begin init_screen:=true; {screen instructions will be logged}
@z
