Knuth's logs of the TRIP test show glue ratios computed in single precision.
This change file gives `glue_ratio` that precision, so that our logs can be
compared with his byte for byte. It comes after trip.ch.

@x
@!glue_ratio=real; {one-word representation of a glue expansion factor}
@y
@!glue_ratio=short_real; {one-word representation of a glue expansion factor}
@z
