Knuth's Pascal had a constant |max_int|, and `gftype.web' uses it without
saying what it is.

@x
@d print(#)==write(#)
@y
@d max_int==@"7FFFFFFF {the largest |integer|}
@d print(#)==write(#)
@z
