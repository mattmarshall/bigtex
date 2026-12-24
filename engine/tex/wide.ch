This change file gives a word of memory the layout it has in TeX Live: two
32-bit halves, and quarters of 16 bits. It comes first, before the change
file that sets the sizes, and every build of \TeX\ has it, the one for the
TRIP test too.

Pointers have 28 bits, as in TeX Live, so that \TeX\ can have more than
65535 words of memory. TeX Live also allows 9000 fonts although
|max_quarterword| is 255 there, because the C type that holds a quarterword
has 16 bits. Here the Pascal type says so: |max_quarterword| stays the
largest value that \TeX\ itself puts in a quarterword, so that the limits it
stands for (255 grouping levels, 255 spanned columns) are TeX Live's, and
|max_font_max| is the largest number a font may have.

@x
@d max_quarterword=255 {largest allowable value in a |quarterword|}
@y
@d max_quarterword=255 {largest allowable value in a |quarterword|}
@d wide_quarterword=@"FFFF {largest value that fits in one}
@d max_font_max=9000 {largest allowable value of |font_max|}
@z

@x
@d max_halfword==65535 {largest allowable value in a |halfword|}
@y
@d max_halfword==@"FFFFFFF {largest allowable value in a |halfword|}
@z

@x
if (font_base<min_quarterword)or(font_max>max_quarterword) then bad:=15;
if font_max>font_base+256 then bad:=16;
@y
if (font_base<min_quarterword)or(max_font_max>wide_quarterword) then bad:=15;
if font_max>font_base+max_font_max then bad:=16;
@z

@x
@!quarterword = min_quarterword..max_quarterword; {1/4 of a word}
@y
@!quarterword = min_quarterword..wide_quarterword; {1/4 of a word}
@z

The table of equivalents has a name for each font.

@x
@d undefined_control_sequence=frozen_null_font+257 {dummy location}
@y
@d undefined_control_sequence=frozen_null_font+max_font_max+1
  {dummy location}
@z

A \.{DVI} file numbers the fonts after the 256th with two bytes. These two
changes are TeX Live's.

@x
begin dvi_out(fnt_def1);
dvi_out(f-font_base-1);@/
@y
begin if f<=256+font_base then
  begin dvi_out(fnt_def1);
  dvi_out(f-font_base-1);
  end
else begin dvi_out(fnt_def1+1);
  dvi_out((f-font_base-1) div @'400);
  dvi_out((f-font_base-1) mod @'400);
  end;
@z

@x
else  begin dvi_out(fnt1); dvi_out(f-font_base-1);
  end;
@y
else if f<=256+font_base then
  begin dvi_out(fnt1); dvi_out(f-font_base-1);
  end
else begin dvi_out(fnt1+1);
  dvi_out((f-font_base-1) div @'400);
  dvi_out((f-font_base-1) mod @'400);
  end;
@z
