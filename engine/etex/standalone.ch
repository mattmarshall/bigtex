This change file comes after TeX Live's etex.ch and lets it be applied to
tex.web alone.

etex.ch is meant to be merged with tex.ch, the change file that adapts \TeX\
to web2c, and uses one thing that tex.ch defines: the limit on nested
expansions.

@x
@!file_name_size=40; {file names shouldn't be longer than this}
@y
@!file_name_size=40; {file names shouldn't be longer than this}
@!expand_depth=10000; {limits recursive calls of |expand| and |scan_expr|}
@z

@x
@!interrupt:integer; {should \TeX\ pause for instructions?}
@y
@!interrupt:integer; {should \TeX\ pause for instructions?}
@!expand_depth_count:integer; {how deep the recursion is now}
@z

@x
interrupt:=0; OK_to_interrupt:=true;
@y
interrupt:=0; OK_to_interrupt:=true; expand_depth_count:=0;
@z
