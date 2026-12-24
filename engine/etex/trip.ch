This change file comes after tex/trip.ch. e-TeX has more strings of its own
than the sizes of the TRIP test leave room for. These two are what "A torture
test for e-TeX" (etripman.tex) asks for at least.

@x
@!max_strings=3000; {maximum number of strings; must not exceed |max_halfword|}
@y
@!max_strings=3300; {maximum number of strings; must not exceed |max_halfword|}
@z

@x
@!pool_size=32000; {maximum number of characters in strings, including all
@y
@!pool_size=40000; {maximum number of characters in strings, including all
@z
