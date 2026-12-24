The routines of \TeX\ that are written in Rust by hand. They are marked
`external' here, as in Pascal; their bodies are in
rust/programs/tex_externals.rs. This change file comes before tex.ch.

@x
@* \[2] The character set.
@y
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
