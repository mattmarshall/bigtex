//! The string pool.
//!
//! Methods of [`Tex`]:
//!
//! - [`make_string`](crate::Tex::make_string): Current string enters the pool.
//! - [`str_eq_buf`](crate::Tex::str_eq_buf): Test equality of strings.
//! - [`get_strings_started`](crate::Tex::get_strings_started): Initializes the string pool, but returns `false` if something goes wrong.
//!
//! # String handling
//!
//! Part 4 of the book, §41 to §56.
//!
//! ## §41
//!
//! Control sequence names and diagnostic messages are variable-length strings
//! of eight-bit characters. Since Pascal does not have a well-developed string
//! mechanism, TeX does all of its string processing by homegrown methods.
//!
//! Elaborate facilities for dynamic strings are not needed, so all of the
//! necessary operations can be handled with a simple data structure.
//! The array [`str_pool`] contains all of the (eight-bit) ASCII codes in all
//! of the strings, and the array [`str_start`] contains indices of the starting
//! points of each string. Strings are referred to by integer numbers, so that
//! string number `s` comprises the characters `str_pool[j]` for
//! `str_start[s]<=j<str_start[s+1]`. Additional integer variables
//! [`pool_ptr`] and [`str_ptr`] indicate the number of entries used so far
//! in [`str_pool`] and [`str_start`], respectively; locations
//! `str_pool[pool_ptr]` and `str_start[str_ptr]` are
//! ready for the next string to be allocated.
//!
//! String numbers 0 to 255 are reserved for strings that correspond to single
//! ASCII characters. This is in accordance with the conventions of `WEB`,
//! which converts single-character strings into the ASCII code number of the
//! single character involved, while it converts other strings into integers
//! and builds a string pool file. Thus, when the string constant `"."` appears
//! in the program below, `WEB` converts it into the integer 46, which is the
//! ASCII code for a period, while `WEB` will convert a string like `"hello"`
//! into some integer greater than 255. String number 46 will presumably be the
//! single character ‘`.`’; but some ASCII codes have no standard visible
//! representation, and TeX sometimes needs to be able to print an arbitrary
//! ASCII character, so the first 256 strings are used to specify exactly what
//! should be printed for each of the 256 possibilities.
//!
//! Elements of the [`str_pool`] array must be ASCII codes that can actually
//! be printed; i.e., they must have an [`xchr`] equivalent in the local
//! character set. (This restriction applies only to preloaded strings,
//! not to those generated dynamically by the user.)
//!
//! Some Pascal compilers won’t pack integers into a single byte unless the
//! integers lie in the range `-128..127`. To accommodate such systems
//! we access the string pool only via macros that can easily be redefined.
//!
//! ## §43
//!
//! Several of the elementary string operations are performed using `WEB`
//! macros instead of Pascal procedures, because many of the
//! operations are done quite frequently and we want to avoid the
//! overhead of procedure calls. For example, here is
//! a simple macro that computes the length of a string.
//!
//! ## §44
//!
//! The length of the current string is called [`cur_length`]:
//!
//! ## §45
//!
//! Strings are created by appending character codes to [`str_pool`].
//! The `append_char` macro, defined here, does not check to see if the
//! value of [`pool_ptr`] has gotten too high; this test is supposed to be
//! made before `append_char` is used. There is also a `flush_char`
//! macro, which erases the last character appended.
//!
//! To test if there is room to append `l` more characters to [`str_pool`],
//! we shall write `str_room(l)`, which aborts TeX and gives an
//! apologetic error message if there isn’t enough room.
//!
//! ## §47
//!
//! To destroy the most recently made string, we say `flush_string`.
//!
//! ## §52
//!
//! The first 128 strings will contain 95 standard ASCII characters, and the
//! other 33 characters will be printed in three-symbol form like ‘`^^A`’
//! unless a system-dependent change is made here. Installations that have
//! an extended character set, where for example `xchr[0o32]=`,
//! would like string 0o32 to be the single character 0o32 instead of the
//! three characters 0o136, 0o136, 0o132 (`^^Z`). On the other hand,
//! even people with an extended character set will want to represent string
//! 0o15 by `^^M`, since 0o15 is [`carriage_return`]; the idea is to
//! produce visible strings instead of tabs or line-feeds or carriage-returns
//! or bell-rings or characters that are treated anomalously in text files.
//!
//! Unprintable characters of codes 128–255 are, similarly, rendered
//! `^^80`–`^^ff`.
//!
//! The boolean expression defined here should be `true` unless TeX internal code number `k` corresponds to a non-troublesome visible
//! symbol in the local character set.  An appropriate formula for the
//! extended character set recommended in *The TeXbook* would, for
//! example, be ‘`k in [0,0o10..0o12,0o14,0o15,0o33,0o177..0o377]`’.
//! If character `k` cannot be printed, and `k<0o200`, then character `k+0o100` or
//! `k-0o100` must be printable; moreover, ASCII codes `[0o41..0o46, 0o60..0o71, 0o136, 0o141..0o146, 0o160..0o171]` must be printable.
//! Thus, at least 80 printable characters are needed.
//!
//! ## §53
//!
//! When the `WEB` system program called `TANGLE` processes the `TEX.WEB`
//! description that you are now reading, it outputs the Pascal program
//! `TEX.PAS` and also a string pool file called `TEX.POOL`. The `INITEX`
//! program reads the latter file, where each string appears as a two-digit decimal
//! length followed by the string itself, and the information is recorded in
//! TeX’s string memory.
//!
//! ## §56
//!
//! The `WEB` operation `@$` denotes the value that should be at the
//! end of this `TEX.POOL` file; any other value means that the wrong pool
//! file has been loaded.
//!
//! [`carriage_return`]: crate::strings::chars::CARRIAGE_RETURN
//! [`cur_length`]: crate::strings::StringPool::cur_length
//! [`pool_ptr`]: field@crate::strings::StringPool::pool_ptr
//! [`str_pool`]: field@crate::strings::StringPool::str_pool
//! [`str_ptr`]: field@crate::strings::StringPool::str_ptr
//! [`str_start`]: field@crate::strings::StringPool::str_start
//! [`xchr`]: field@crate::strings::StringPool::xchr

use crate::Tex;
use crate::config::{MAX_STRINGS, POOL_NAME, POOL_SIZE, STRING_VACANCIES};
use crate::input::files::a_close;
use pascal_rt::{TextFile, boxed, index, set_text, take, zero};

pub mod chars;

pub const POOL: &[u8] = b"11buffer size\n09pool size\n17number of strings\n03???\n13m2d5c2l5x2v5i\n28End of file on the terminal!\n02! \n42(That makes 100 errors; please try again.)\n02? \n22You want to edit file \n09 at line \n60Type <return> to proceed, S to scroll future error messages,\n44R to run without stopping, Q to run quietly,\n23I to insert something, \n20E to edit your file,\n561 or ... or 9 to ignore the next 1 to 9 tokens of input,\n22H for help, X to quit.\n13OK, entering \n09batchmode\n11nonstopmode\n10scrollmode\n03...\n07insert>\n44I have just deleted some text, as you asked.\n48You can now delete more, or insert, or whatever.\n50Sorry, I don't know how to help in this situation.\n36Maybe you should try asking a human?\n42Sorry, I already gave what help I could...\n59An error might have occurred before I noticed any problems.\n45``If all else fails, read the instructions.''\n02 (\n14Emergency stop\n30TeX capacity exceeded, sorry [\n44If you really absolutely need more capacity,\n35you can ask a wizard to enlarge me.\n19This can't happen (\n59I'm broken. Please show this to someone who can fix can fix\n35I can't go on meeting you like this\n55One of your faux pas seems to have wounded me deeply...\n59in fact, I'm barely conscious. Please fix it and try again.\n12Interruption\n09You rang?\n58Try to insert an instruction for me (e.g., `I\\showlists'),\n43unless you just want to quit by typing `X'.\n16main memory size\n24AVAIL list clobbered at \n31Double-AVAIL list clobbered at \n24Doubly free location at \n12Bad flag at \n14New busy locs:\n05LINK(\n05INFO(\n02[]\n10CLOBBERED.\n04foul\n03fil\n06 plus \n07 minus \n03 []\n26Bad link, display aborted.\n04etc.\n18Unknown node type!\n05unset\n04box(\n02)x\n10, shifted \n09 columns)\n10, stretch \n09, shrink \n11, glue set \n02- \n03< -\n05rule(\n06insert\n15, natural size \n08; split(\n14); float cost \n04glue\n09nonscript\n05mskip\n02mu\n00\n08leaders \n04kern\n13 (for accent)\n05mkern\n04math\n02on\n03off\n13, surrounded \n11 (ligature \n08penalty \n13discretionary\n11 replacing \n04mark\n07vadjust\n08flushing\n07copying\n08vertical\n10horizontal\n12display math\n02no\n17internal vertical\n21restricted horizontal\n05 mode\n18semantic nest size\n04### \n17 entered at line \n10 (language\n10:hyphenmin\n18 (\\output routine)\n25### recent contributions:\n10prevdepth \n07ignored\n11, prevgraf \n05 line\n12spacefactor \n19, current language \n31this will begin denominator of:\n08lineskip\n12baselineskip\n07parskip\n16abovedisplayskip\n16belowdisplayskip\n21abovedisplayshortskip\n21belowdisplayshortskip\n08leftskip\n09rightskip\n07topskip\n12splittopskip\n07tabskip\n09spaceskip\n10xspaceskip\n11parfillskip\n10thinmuskip\n09medmuskip\n11thickmuskip\n25[unknown glue parameter!]\n04skip\n06muskip\n02pt\n06output\n08everypar\n09everymath\n12everydisplay\n09everyhbox\n09everyvbox\n08everyjob\n07everycr\n07errhelp\n04toks\n08parshape\n03box\n04void\n12current font\n08textfont\n10scriptfont\n16scriptscriptfont\n07catcode\n06lccode\n06uccode\n06sfcode\n08mathcode\n12pretolerance\n09tolerance\n11linepenalty\n13hyphenpenalty\n15exhyphenpenalty\n11clubpenalty\n12widowpenalty\n19displaywidowpenalty\n13brokenpenalty\n12binoppenalty\n10relpenalty\n17predisplaypenalty\n18postdisplaypenalty\n16interlinepenalty\n20doublehyphendemerits\n19finalhyphendemerits\n11adjdemerits\n03mag\n15delimiterfactor\n09looseness\n04time\n03day\n05month\n04year\n14showboxbreadth\n12showboxdepth\n08hbadness\n08vbadness\n07pausing\n13tracingonline\n13tracingmacros\n12tracingstats\n17tracingparagraphs\n12tracingpages\n13tracingoutput\n16tracinglostchars\n15tracingcommands\n15tracingrestores\n06uchyph\n13outputpenalty\n13maxdeadcycles\n09hangafter\n15floatingpenalty\n10globaldefs\n03fam\n10escapechar\n17defaulthyphenchar\n15defaultskewchar\n11endlinechar\n11newlinechar\n08language\n13lefthyphenmin\n14righthyphenmin\n14holdinginserts\n17errorcontextlines\n28[unknown integer parameter!]\n05count\n07delcode\n09parindent\n12mathsurround\n13lineskiplimit\n05hsize\n05vsize\n08maxdepth\n13splitmaxdepth\n11boxmaxdepth\n05hfuzz\n05vfuzz\n18delimitershortfall\n18nulldelimiterspace\n11scriptspace\n14predisplaysize\n12displaywidth\n13displayindent\n12overfullrule\n10hangindent\n07hoffset\n07voffset\n16emergencystretch\n26[unknown dimen parameter!]\n05dimen\n06EQUIV(\n12notexpanded:\n09hash size\n06csname\n09endcsname\n11IMPOSSIBLE.\n12NONEXISTENT.\n06accent\n07advance\n15afterassignment\n10aftergroup\n10begingroup\n04char\n09delimiter\n06divide\n08endgroup\n11expandafter\n04font\n09fontdimen\n06halign\n05hrule\n12ignorespaces\n10mathaccent\n08mathchar\n10mathchoice\n08multiply\n07noalign\n10noboundary\n08noexpand\n04omit\n07penalty\n08prevgraf\n07radical\n04read\n05relax\n06setbox\n03the\n06valign\n07vcenter\n05vrule\n09save size\n15grouping levels\n08curlevel\n09retaining\n09restoring\n05SAVE(\n28Incompatible magnification (\n02);\n36 the previous value will be retained\n58I can handle only one magnification ratio per job. So I've\n59reverted to the magnification you used earlier on this run.\n46Illegal magnification has been changed to 1000\n52The magnification ratio must be between 1 and 32768.\n04ETC.\n04BAD.\n02->\n22begin-group character \n20end-group character \n21math shift character \n26macro parameter character \n22superscript character \n20subscript character \n25end of alignment template\n12blank space \n11the letter \n14the character \n23[unknown command code!]\n02: \n08Runaway \n10definition\n08argument\n08preamble\n04text\n03<*>\n09<insert> \n06<read \n02l.\n11<argument> \n11<template> \n16<recently read> \n19<to be read again> \n16<inserted text> \n09<output> \n11<everypar> \n12<everymath> \n15<everydisplay> \n12<everyhbox> \n12<everyvbox> \n11<everyjob> \n10<everycr> \n07<mark> \n08<write> \n16input stack size\n05write\n48(interwoven alignment preambles are not allowed)\n17text input levels\n03par\n11Incomplete \n34; all text was ignored after line \n54A forbidden control sequence occurred in skipped text.\n59This kind of error happens when you say `\\if...' and forget\n59the matching `\\fi'. I've inserted a `\\fi'; this might work.\n53The file ended while I was skipping conditional text.\n10File ended\n32Forbidden control sequence found\n16 while scanning \n04 of \n46I suspect you have forgotten a `}', causing me\n41to read past where you wanted me to stop.\n49I'll try to recover; but if the error is serious,\n51you'd better type `E' or `X' now and fix your file.\n03use\n39Text line contains an invalid character\n53A funny symbol that I can't read has just been input.\n48Continue, and I'll forget that it ever happened.\n37(Please type a command or say `\\end')\n38*** (job aborted, no legal \\end found)\n02=>\n26Undefined control sequence\n47The control sequence at the end of the top line\n52of your error message was never \\def'ed. If you have\n55misspelled it (e.g., `\\hobx'), type `I' and the correct\n51spelling (e.g., `I\\hbox'). Otherwise just continue,\n45and I'll forget about whatever was undefined.\n08Missing \n09 inserted\n53The control sequence marked <to be read again> should\n42not appear between \\csname and \\endcsname.\n05input\n08endinput\n07topmark\n09firstmark\n07botmark\n14splitfirstmark\n12splitbotmark\n20parameter stack size\n12Argument of \n15 has an extra }\n58I've run across a `}' that doesn't seem to match anything.\n52For example, `\\def\\a#1{...}' and `\\a}' would produce\n54this error. If you simply proceed now, the `\\par' that\n52I've just inserted will cause me to report a runaway\n54argument that might be the root of the problem. But if\n57your `}' was spurious, just type `2' and it will go away.\n23Paragraph ended before \n13 was complete\n58I suspect you've forgotten a `}', causing me to apply this\n54control sequence to too much text. How can we recover?\n59My plan is to forget the whole thing and hope for the best.\n07Use of \n29 doesn't match its definition\n54If you say, e.g., `\\def\\a1{...}', then you must always\n52put `1' after `\\a', since control sequence names are\n52made up of letters only. The macro here has not been\n51followed by the required stuff, so I'm ignoring it.\n02<-\n18Missing { inserted\n52A left brace was mandatory here, so I've put one in.\n55You might want to delete and/or insert some corrections\n48so that I will find a matching right brace soon.\n54(If you're confused by all this, try typing `I}' now.)\n23Incompatible glue units\n52I'm going to assume that 1mu=1pt when they're mixed.\n31Missing number, treated as zero\n47A number should have been here; I inserted `0'.\n54(If you can't figure out why I needed to see a number,\n51look up `weird error' in the index to The TeXbook.)\n11spacefactor\n09prevdepth\n10deadcycles\n15insertpenalties\n02wd\n02ht\n02dp\n11lastpenalty\n08lastkern\n08lastskip\n11inputlineno\n07badness\n09Improper \n54You can refer to \\spacefactor only in horizontal mode;\n54you can refer to \\prevdepth only in vertical mode; and\n48neither of these is meaningful inside \\write. So\n52I'm forgetting what you said and using zero instead.\n15You can't use `\n08' after \n17Bad register code\n44A register number must be between 0 and 255.\n27I changed this one to zero.\n18Bad character code\n45A character number must be between 0 and 255.\n10Bad number\n51Since I expected to read a number between 0 and 15,\n12Bad mathchar\n46A mathchar number must be between 0 and 32767.\n18Bad delimiter code\n56A numeric delimiter code must be between 0 and 2^{27}-1.\n28Improper alphabetic constant\n56A one-character control sequence belongs after a ` mark.\n37So I'm essentially inserting \\0 here.\n14Number too big\n54I can only go up to 2147483647='17777777777=\"7FFFFFFF,\n42so I'm using that number instead of yours.\n04true\n25Illegal unit of measure (\n18replaced by filll)\n35I dddon't go any higher than filll.\n02em\n02ex\n12mu inserted)\n48The unit of measurement in math glue must be mu.\n51To recover gracefully from this error, it's best to\n52delete the erroneous units; e.g., type `2' to delete\n45two letters. (See Chapter 27 of The TeXbook.)\n02in\n02pc\n02cm\n02mm\n02bp\n02dd\n02cc\n02sp\n12pt inserted)\n49Dimensions can be in units of em, ex, in, pt, pc,\n50cm, mm, dd, cc, bp, or sp; but yours is a new one!\n59I'll assume that you meant to say pt, for printer's points.\n19Dimension too large\n50I can't work with sizes bigger than about 19 feet.\n46Continue and I'll use the largest value I can.\n04plus\n05minus\n05width\n06height\n05depth\n06number\n12romannumeral\n06string\n07meaning\n08fontname\n07jobname\n04 at \n60Where was the left brace? You said something like `\\def\\a}',\n43which I'm going to interpret as `\\def\\a{}'.\n32You already have nine parameters\n45I'm going to ignore the # sign you just used,\n38as well as the token that followed it.\n41Parameters must be numbered consecutively\n57I've inserted the digit you should have used after the #.\n36Type `1' to delete what you did use.\n42Illegal parameter number in definition of \n41You meant to type ## instead of #, right?\n56Or maybe a } was forgotten somewhere earlier, and things\n58are all screwed up? I'm going to assume that you meant ##.\n49*** (cannot \\read from terminal in nonstop modes)\n18File ended within \n33This \\read has unbalanced braces.\n02if\n05ifcat\n05ifnum\n05ifdim\n05ifodd\n07ifvmode\n07ifhmode\n07ifmmode\n07ifinner\n06ifvoid\n06ifhbox\n06ifvbox\n03ifx\n05ifeof\n06iftrue\n07iffalse\n06ifcase\n02fi\n02or\n04else\n06Extra \n44I'm ignoring this; it doesn't match any \\if.\n06{true}\n07{false}\n23Missing = inserted for \n48I was expecting to see `<', `=', or `>'. Didn't.\n06{case \n10TeXinputs:\n09TeXfonts:\n04.fmt\n15input file name\n19I can't find file `\n23I can't write on file `\n02'.\n04.tex\n43(Press Enter to retry, or Control-D to exit\n29; default file extension is `\n20Please type another \n45*** (job aborted, file error in nonstop mode)\n04.dvi\n20file name for output\n06texput\n04.log\n02**\n20transcript file name\n02  \n02./\n08nullfont\n05Font \n08 scaled \n36 not loadable: Bad metric (TFM) file\n42 not loadable: Metric (TFM) file not found\n50I wasn't able to read the size data for this font,\n40so I will ignore the font specification.\n48[Wizards can fix TFM files using TFtoPL/PLtoTF.]\n46You might try inserting a different font spec;\n57e.g., type `I\\font<same font id>=<substitute font name>'.\n04.tfm\n33 not loaded: Not enough room left\n52I'm afraid I won't be able to make use of this font,\n55because my memory for character-size data is too small.\n51If you're really stuck, ask a wizard to enlarge me.\n58Or maybe try `I\\font<same font id>=<name of loaded font>'.\n23Missing font identifier\n42I was looking for a control sequence whose\n42current meaning has been defined by \\font.\n10 has only \n21 fontdimen parameters\n51To increase the number of font parameters, you must\n53use \\fontdimen immediately after the \\font is loaded.\n11font memory\n31Missing character: There is no \n09 in font \n12 TeX output \n08vlistout\n31Completed box being shipped out\n21Memory usage before: \n08 after: \n19; still untouched: \n31Huge page cannot be shipped out\n50The page just created is more than 18 feet tall or\n58more than 18 feet wide, so I suspect something went wrong.\n35The following box has been deleted:\n19No pages of output.\n18Output written on \n05 page\n02, \n08 bytes).\n02to\n06spread\n09Underfull\n05Loose\n16 \\hbox (badness \n38) has occurred while \\output is active\n24) in paragraph at lines \n24) in alignment at lines \n02--\n19) detected at line \n16Overfull \\hbox (\n11pt too wide\n21Tight \\hbox (badness \n05vpack\n16 \\vbox (badness \n16Overfull \\vbox (\n11pt too high\n21Tight \\vbox (badness \n02{}\n12displaystyle\n09textstyle\n11scriptstyle\n17scriptscriptstyle\n14Unknown style!\n07mathord\n06mathop\n07mathbin\n07mathrel\n08mathopen\n09mathclose\n09mathpunct\n09mathinner\n08overline\n09underline\n04left\n05right\n06limits\n08nolimits\n20fraction, thickness \n09= default\n17, left-delimiter \n18, right-delimiter \n25 is undefined (character \n54Somewhere in the math formula just ended, you used the\n60stated character from an undefined font family. For example,\n58plain TeX doesn't allow \\it or \\sl in subscripts. Proceed,\n52and I'll try to forget that I needed that character.\n06mlist1\n06mlist2\n06mlist3\n640234000122*4000133**3**344*0400400*000000234000111*1111112341011\n06mlist4\n12 inside $$'s\n53Displays can use special alignments (like \\eqalignno)\n57only if nothing but the alignment itself is between $$'s.\n58So I've deleted the formulas that preceded this alignment.\n04span\n02cr\n04crcr\n11endtemplate\n24alignment tab character \n40Missing # inserted in alignment preamble\n50There should be exactly one # between &'s, when an\n56\\halign or \\valign is being set up. In this case you had\n47none, so I've put one in; maybe that will work.\n29Only one # is allowed per tab\n49more than one, so I'm ignoring all but the first.\n04endv\n40Extra alignment tab has been changed to \n52You have given more \\span or & marks than there were\n58in the preamble to the \\halign or \\valign now in progress.\n50So I'll assume that you meant to type \\cr instead.\n09256 spans\n06align1\n06align0\n44Infinite glue shrinkage found in a paragraph\n52The paragraph just ended includes some glue that has\n54infinite shrinkability, e.g., `\\hskip 0pt minus 1fil'.\n54Such glue doesn't belong there---it allows a paragraph\n59of any length to fit on one line. But it's safe to proceed,\n55since the offensive shrinkability has been made finite.\n05disc1\n05disc2\n02@@\n07: line \n03 t=\n06 -> @@\n07 via @@\n03 b=\n03 p=\n03 d=\n10@firstpass\n11@secondpass\n14@emergencypass\n09paragraph\n05disc3\n05disc4\n13line breaking\n05HYPH(\n11hyphenation\n16 will be flushed\n48Hyphenation exceptions must contain only letters\n51and hyphens. But continue; I'll forgive and forget.\n12Not a letter\n50Letters in \\hyphenation words must have \\lccode>0.\n47Proceed; I'll ignore the character I just read.\n20exception dictionary\n18pattern memory ops\n31pattern memory ops per language\n14pattern memory\n13Too late for \n08patterns\n53All patterns must be given before typesetting begins.\n04Bad \n17(See Appendix H.)\n09Nonletter\n17Duplicate pattern\n07pruning\n09vertbreak\n48Infinite glue shrinkage found in box being split\n52The box you are \\vsplitting contains some infinitely\n57shrinkable glue, e.g., `\\vss' or `\\vskip 0pt minus 1fil'.\n59Such glue doesn't belong there; but you can safely proceed,\n06vsplit\n09 needs a \n04vbox\n44The box you are trying to split is an \\hbox.\n49I can't split such a box, so I'll leave it alone.\n08pagegoal\n09pagetotal\n11pagestretch\n14pagefilstretch\n15pagefillstretch\n16pagefilllstretch\n10pageshrink\n09pagedepth\n04fill\n05filll\n17### current page:\n28 (held over for next output)\n13total height \n13 goal height \n06 adds \n03, #\n12 might split\n15%% goal height=\n12, max depth=\n38Insertions can only be added to a vbox\n40Tut tut: You're trying to \\insert into a\n41\\box register that now contains an \\hbox.\n47Proceed, and I'll discard its present contents.\n04page\n45Infinite glue shrinkage found on current page\n52The page about to be output contains some infinitely\n03 g=\n03 c=\n38Infinite glue shrinkage inserted from \n53The correction glue for page breaking with insertions\n52must have finite shrinkability. But you may proceed,\n07% split\n04 to \n15255 is not void\n53You shouldn't use \\box255 except in \\output routines.\n14Output loop---\n24 consecutive dead cycles\n57I've concluded that your \\output is awry; it never does a\n55\\shipout, so I'm shipping \\box255 out myself. Next time\n58increase \\maxdeadcycles if you want me to be more patient!\n25Unbalanced output routine\n58Your sneaky output routine has problematic {'s and/or }'s.\n41I can't handle that very well; good luck.\n33Output routine didn't use all of \n43Your \\output commands should empty \\box255,\n34e.g., by saying `\\shipout\\box255'.\n43Proceed; I'll discard its present contents.\n18Missing $ inserted\n56I've inserted a begin-math/end-math symbol since I think\n48you left one out. Proceed, with fingers crossed.\n05' in \n50Sorry, but I'm not programmed to handle this case;\n45I'll just pretend that you didn't ask for it.\n49If you're in the wrong mode, you might be able to\n58return to the right one by typing `I}' or `I$' or `I\\par'.\n03end\n04dump\n05hskip\n04hfil\n05hfill\n03hss\n07hfilneg\n05vskip\n04vfil\n05vfill\n03vss\n07vfilneg\n52I've inserted something that you may have forgotten.\n32(See the <inserted text> above.)\n48With luck, this will get me unwedged. But if you\n55really didn't forget anything, try typing `2' now; then\n56my insertion and my current dilemma will both disappear.\n06right.\n58Things are pretty mixed up, but I think the worst is over.\n12Too many }'s\n42You've closed more groups than you opened.\n51Such booboos are generally harmless, so keep going.\n10rightbrace\n22Extra }, or forgotten \n58I've deleted a group-closing symbol because it seems to be\n59spurious, as in `$x}$'. But perhaps the } is legitimate and\n59you forgot something else, as in `\\hbox{$x}'. In such cases\n58the way to recover is to insert both the forgotten and the\n40deleted material, e.g., by typing `I$}'.\n08moveleft\n09moveright\n05raise\n05lower\n04copy\n07lastbox\n04vtop\n04hbox\n07shipout\n07leaders\n08cleaders\n08xleaders\n35Leaders not followed by proper glue\n56You should say `\\leaders <box or rule><hskip or vskip>'.\n50I found the <box or rule>, but there's no suitable\n48<hskip or vskip>, so I'm ignoring these leaders.\n34Sorry; this \\lastbox will be void.\n58Sorry...I usually can't take things from the current page.\n37This \\lastbox will therefore be void.\n21Missing `to' inserted\n48I'm working on `\\vsplit<box number> to <dimen>';\n31will look for the <dimen> next.\n31A <box> was supposed to be here\n57I was expecting to see \\hbox or \\vbox or \\copy or \\box or\n59something like that. So you might find something missing in\n53your output. But keep trying; you can fix this later.\n06indent\n08noindent\n26' here except with leaders\n52To put a horizontal rule in an hbox or an alignment,\n56you should use \\leaders or \\hrulefill (see The TeXbook).\n10You can't \n45I'm changing to \\insert0; box 255 is special.\n32Try `I\\vskip-\\lastskip' instead.\n31Try `I\\kern-\\lastkern' instead.\n46Perhaps you can make the output routine do it.\n09unpenalty\n06unkern\n06unskip\n06unhbox\n07unhcopy\n06unvbox\n07unvcopy\n34Incompatible list can't be unboxed\n35Sorry, Pandora. (You sneaky devil.)\n58I refuse to unbox an \\hbox in vertical mode or vice versa.\n40And I can't open any boxes in math mode.\n13Illegal math \n54Sorry: The third part of a discretionary break must be\n57empty, in math formulas. I had to delete your third part.\n30Discretionary list is too long\n50Wow---I never thought anybody would tweak me here.\n56You can't seriously need such a huge discretionary list?\n27Improper discretionary list\n54Discretionary lists must contain only boxes and kerns.\n53The following discretionary sublist has been deleted:\n18Missing } inserted\n45I've put in what seems to be necessary to fix\n44the current column of the current alignment.\n43Try to go on, since this might almost work.\n10Misplaced \n55I can't figure out why you would want to use a tab mark\n50here. If you just want an ampersand, the remedy is\n52simple: Just type `I\\&' now. But if some right brace\n52up above has ended a previous alignment prematurely,\n52you're probably due for more error messages, and you\n57might try typing `S' now just to see what is salvageable.\n57or \\cr or \\span just now. If something like a right brace\n46I expect to see \\noalign only after the \\cr of\n49an alignment. Proceed, and I'll ignore this case.\n56I expect to see \\omit only after tab marks or the \\cr of\n53I'm guessing that you meant to end an alignment here.\n50I'm ignoring this, since I wasn't doing a \\csname.\n04eqno\n05leqno\n13displaylimits\n42Limit controls must follow a math operator\n57I'm ignoring this misplaced \\limits or \\nolimits command.\n30Missing delimiter (. inserted)\n52I was expecting to see something like `(' or `\\{' or\n55`\\}' here. If you typed, e.g., `{' instead of `\\{', you\n57should probably delete the `{' by typing `1' now, so that\n52braces don't get unbalanced. Otherwise just proceed.\n54Acceptable delimiters are characters whose \\delcode is\n58nonnegative, or you can use `\\delimiter <delimiter code>'.\n11Please use \n25 for accents in math mode\n55I'm changing \\accent to \\mathaccent here; wish me luck.\n59(Accents are not the same in formulas as they are in text.)\n18Double superscript\n43I treat `x^1^2' essentially like `x^1{}^2'.\n16Double subscript\n43I treat `x_1_2' essentially like `x_1{}_2'.\n05above\n04over\n04atop\n15abovewithdelims\n14overwithdelims\n14atopwithdelims\n35Ambiguous; you need another { and }\n55I'm ignoring this fraction specification, since I don't\n52know whether a construction like `x \\over y \\over z'\n53means `{x \\over y} \\over z' or `x \\over {y \\over z}'.\n49I'm ignoring a \\right that had no matching \\left.\n47Math formula deleted: Insufficient symbol fonts\n50Sorry, but I can't typeset math unless \\textfont 2\n50and \\scriptfont 2 and \\scriptscriptfont 2 have all\n50the \\fontdimen values needed in math symbol fonts.\n50Math formula deleted: Insufficient extension fonts\n50Sorry, but I can't typeset math unless \\textfont 3\n50and \\scriptfont 3 and \\scriptscriptfont 3 have all\n53the \\fontdimen values needed in math extension fonts.\n31Display math should end with $$\n59The `$' that I just saw supposedly matches a previous `$$'.\n49So I shall assume that you typed `$$' both times.\n07display\n19Missing $$ inserted\n04long\n05outer\n06global\n03def\n04gdef\n04edef\n04xdef\n06prefix\n29You can't use a prefix with `\n55I'll pretend you didn't say \\long or \\outer or \\global.\n06' or `\n08' with `\n49I'll pretend you didn't say \\long or \\outer here.\n33Missing control sequence inserted\n52Please don't say `\\def cs{...}', say `\\def\\cs{...}'.\n59I've inserted an inaccessible control sequence so that your\n60definition will be completed without mixing me up too badly.\n53You can recover graciously from this error, if you're\n42careful; see exercise 27.2 in The TeXbook.\n12inaccessible\n03let\n09futurelet\n07chardef\n11mathchardef\n08countdef\n08dimendef\n07skipdef\n09muskipdef\n07toksdef\n44You should have said `\\read<number> to \\cs'.\n34I'm going to look for the \\cs now.\n14Invalid code (\n29), should be in the range 0..\n21), should be at most \n54I'm going to use 0 instead of that illegal code value.\n02by\n19Arithmetic overflow\n50I can't carry out that multiplication or division,\n33since the result is out of range.\n55I'm forgetting what you said and not changing anything.\n57Sorry, \\setbox is not allowed after \\halign in a display,\n45or between \\accent and an accented character.\n16Bad space factor\n47I allow only values in the range 1..32767 here.\n37I allow only nonnegative values here.\n37Patterns can be loaded only by INITEX\n10hyphenchar\n08skewchar\n04FONT\n02at\n06scaled\n20Improper `at' size (\n21pt), replaced by 10pt\n50I can only handle fonts at positive sizes that are\n56less than 2048pt, so I've changed what you said to 10pt.\n12select font \n13errorstopmode\n06openin\n07closein\n07message\n10errmessage\n31(That was another \\errmessage.)\n50This error message was generated by an \\errmessage\n43command, so I can't give any explicit help.\n54Pretend that you're Hercule Poirot: Examine all clues,\n41and deduce the truth by order and method.\n09lowercase\n09uppercase\n04show\n07showbox\n07showthe\n09showlists\n57This isn't an error message; I'm just \\showing something.\n46Type `I\\show...' to show more (e.g., \\show\\cs,\n43\\showthe\\count10, \\showbox255, \\showlists).\n54And type `I\\tracingonline=1\\show...' to show boxes and\n57lists on your terminal as well as in the transcript file.\n02> \n09undefined\n05macro\n10long macro\n11outer macro\n17outer endtemplate\n06> \\box\n02OK\n26 (see the transcript file)\n09 (INITEX)\n29You can't dump inside a group\n24`{...\\dump}' is a no-no.\n25 strings of total length \n43 memory locations dumped; current usage is \n30 multiletter control sequences\n24 words of font info for \n15 preloaded font\n05\\font\n22 hyphenation exception\n27Hyphenation trie of length \n05 has \n03 op\n08 out of \n14 for language \n19 (preloaded format=\n16format file name\n26Beginning to dump on file \n22Transcript written on \n02 )\n13end occurred \n24inside a group at level \n05when \n09 on line \n16 was incomplete)\n52(see the transcript file for additional information)\n35(\\dump is performed only by INITEX)\n21debug # (-1 to exit):\n07openout\n08closeout\n07special\n09immediate\n11setlanguage\n20[unknown extension!]\n04ext1\n12 (hyphenmin \n08whatsit?\n04ext2\n04ext3\n08endwrite\n24Unbalanced write command\n59On this page there's a \\write with fewer real {'s than }'s.\n04ext4\n16output file name\n*354103830\n";

/// For variables that point into `str_pool`.
///
/// §41
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PoolPointer(pub i32);

index!(PoolPointer);

/// For variables that point into `str_start`.
///
/// §41
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct StrNumber(pub i32);

index!(StrNumber);

/// The string pool.
pub struct StringPool {
    /// Specifies conversion of input characters.
    ///
    /// §23
    pub xord: Box<[u8]>,
    /// Specifies conversion of output characters.
    ///
    /// §23
    pub xchr: Box<[u8]>,
    /// The characters.
    ///
    /// §42
    pub str_pool: Box<[u8]>,
    /// The starting pointers.
    ///
    /// §42
    pub str_start: Box<[PoolPointer]>,
    /// First unused position in [`str_pool`].
    ///
    /// §42
    ///
    /// [`str_pool`]: field@crate::strings::StringPool::str_pool
    pub pool_ptr: PoolPointer,
    /// Number of the current string being created.
    ///
    /// §42
    pub str_ptr: StrNumber,
    /// The starting value of [`pool_ptr`].
    ///
    /// §42
    ///
    /// [`pool_ptr`]: field@crate::strings::StringPool::pool_ptr
    pub init_pool_ptr: PoolPointer,
    /// The starting value of [`str_ptr`].
    ///
    /// §42
    ///
    /// [`str_ptr`]: field@crate::strings::StringPool::str_ptr
    pub init_str_ptr: StrNumber,
    /// The string-pool file output by `TANGLE`.
    ///
    /// §53
    pub pool_file: TextFile,
}

impl Default for StringPool {
    fn default() -> Self {
        StringPool {
            xord: boxed(256),
            xchr: boxed(256),
            str_pool: boxed(6250001),
            str_start: boxed(500001),
            pool_ptr: PoolPointer(0),
            str_ptr: StrNumber(0),
            init_pool_ptr: PoolPointer(0),
            init_str_ptr: StrNumber(0),
            pool_file: zero(),
        }
    }
}

impl StringPool {
    /// The number of characters in string number \#.
    ///
    /// §43
    pub fn length(&self, p: StrNumber) -> i32 {
        self.str_start[(p + 1).index()] - self.str_start[p.index()]
    }

    /// §44
    pub fn cur_length(&self) -> i32 {
        self.pool_ptr - self.str_start[self.str_ptr.index()]
    }

    /// Test equality of strings.
    ///
    /// Here is a similar routine, but it compares two strings in the string pool,
    /// and it does not assume that they have the same length.
    ///
    /// §49
    pub fn str_eq_str(&mut self, mut s: StrNumber, mut t: StrNumber) -> bool {
        let mut ret: bool = false;
        let mut j: PoolPointer = PoolPointer(0);
        let mut k: PoolPointer = PoolPointer(0);
        let mut result: bool = false;
        'l45: {
            result = false;
            if self.length(s) != self.length(t) {
                break 'l45;
            }
            j = self.str_start[s.index()];
            k = self.str_start[t.index()];
            while j < self.str_start[(s + 1).index()] {
                if self.str_pool[j.index()] as i32 != self.str_pool[k.index()] as i32 {
                    break 'l45;
                }
                j += 1;
                k += 1;
            }
            result = true;
        };
        ret = result;
        ret
    }
}

/// # The string pool
///
/// See [`strings`](crate::strings).
impl Tex {
    /// Current string enters the pool.
    ///
    /// Once a sequence of characters has been appended to [`str_pool`], it
    /// officially becomes a string when the function `make_string` is called.
    /// This function returns the identification number of the new string as its
    /// value.
    ///
    /// §46
    ///
    /// [`str_pool`]: field@crate::strings::StringPool::str_pool
    pub fn make_string(&mut self) -> StrNumber {
        let mut ret: StrNumber = StrNumber(0);
        if self.strings.str_ptr == MAX_STRINGS {
            self.overflow(StrNumber(258), MAX_STRINGS - self.strings.init_str_ptr.0);
        }
        self.strings.str_ptr += 1;
        self.strings.str_start[self.strings.str_ptr.index()] = self.strings.pool_ptr;
        ret = self.strings.str_ptr - 1;
        ret
    }

    /// Test equality of strings.
    ///
    /// The following subroutine compares string `s` with another string of the
    /// same length that appears in [`buffer`] starting at position `k`;
    /// the result is `true` if and only if the strings are equal.
    /// Empirical tests indicate that `str_eq_buf` is used in such a way that
    /// it tends to return `true` about 80 percent of the time.
    ///
    /// §48
    ///
    /// [`buffer`]: field@crate::input::Input::buffer
    pub fn str_eq_buf(&mut self, mut s: StrNumber, mut k: i32) -> bool {
        let mut ret: bool = false;
        let mut j: PoolPointer = PoolPointer(0);
        let mut result: bool = false;
        'l45: {
            j = self.strings.str_start[s.index()];
            while j < self.strings.str_start[(s + 1).index()] {
                if self.strings.str_pool[j.index()] as i32
                    != self.input.buffer[k as usize] as i32
                {
                    result = false;
                    break 'l45;
                }
                j += 1;
                k += 1;
            }
            result = true;
        };
        ret = result;
        ret
    }

    /// Initializes the string pool, but returns `false` if something goes wrong.
    ///
    /// The initial values of [`str_pool`], [`str_start`], [`pool_ptr`],
    /// and [`str_ptr`] are computed by the `INITEX` program, based in part
    /// on the information that `WEB` has output while processing TeX.
    ///
    /// §50
    ///
    /// [`pool_ptr`]: field@crate::strings::StringPool::pool_ptr
    /// [`str_pool`]: field@crate::strings::StringPool::str_pool
    /// [`str_ptr`]: field@crate::strings::StringPool::str_ptr
    /// [`str_start`]: field@crate::strings::StringPool::str_start
    pub fn get_strings_started(&mut self) -> bool {
        let mut ret: bool = false;
        let mut k: i32 = 0;
        let mut l: i32 = 0;
        let mut m: u8 = 0;
        let mut n: u8 = 0;
        let mut g: StrNumber = StrNumber(0);
        let mut a: i32 = 0;
        let mut c: bool = false;
        self.strings.pool_ptr = PoolPointer(0);
        self.strings.str_ptr = StrNumber(0);
        self.strings.str_start[0] = PoolPointer(0);
        for i0 in 0..=255 {
            k = i0;
            if k < 32 || k > 126 {
                self.strings.str_pool[self.strings.pool_ptr.index()] = 94;
                self.strings.pool_ptr += 1;
                self.strings.str_pool[self.strings.pool_ptr.index()] = 94;
                self.strings.pool_ptr += 1;
                if k < 64 {
                    self.strings.str_pool[self.strings.pool_ptr.index()] = (k + 64)
                        as u8;
                    self.strings.pool_ptr += 1;
                } else if k < 128 {
                    self.strings.str_pool[self.strings.pool_ptr.index()] = (k - 64)
                        as u8;
                    self.strings.pool_ptr += 1;
                } else {
                    l = k / 16;
                    if l < 10 {
                        self.strings.str_pool[self.strings.pool_ptr.index()] = (l + 48)
                            as u8;
                        self.strings.pool_ptr += 1;
                    } else {
                        self.strings.str_pool[self.strings.pool_ptr.index()] = (l + 87)
                            as u8;
                        self.strings.pool_ptr += 1;
                    };
                    l = k % 16;
                    if l < 10 {
                        self.strings.str_pool[self.strings.pool_ptr.index()] = (l + 48)
                            as u8;
                        self.strings.pool_ptr += 1;
                    } else {
                        self.strings.str_pool[self.strings.pool_ptr.index()] = (l + 87)
                            as u8;
                        self.strings.pool_ptr += 1;
                    };
                };
            } else {
                self.strings.str_pool[self.strings.pool_ptr.index()] = k as u8;
                self.strings.pool_ptr += 1;
            };
            g = self.make_string();
        }
        set_text(&mut self.files.name_of_file, &POOL_NAME);
        if {
            let mut t1 = take(&mut self.strings.pool_file);
            let r2 = self.files.a_open_in(&mut t1);
            self.strings.pool_file = t1;
            r2
        } {
            c = false;
            loop {
                if self.strings.pool_file.eof() {
                    self.printer.term_out.write_text(b"! TEX.POOL has no check sum.");
                    self.printer.term_out.write_ln();
                    let mut t3 = take(&mut self.strings.pool_file);
                    let r4 = a_close(&mut t3);
                    self.strings.pool_file = t3;
                    r4;
                    ret = false;
                    return ret;
                }
                m = self.strings.pool_file.cur;
                self.strings.pool_file.get();
                n = self.strings.pool_file.cur;
                self.strings.pool_file.get();
                if m == b'*' {
                    a = 0;
                    k = 1;
                    'l30: loop {
                        if (self.strings.xord[n as usize] as i32) < 48
                            || self.strings.xord[n as usize] as i32 > 57
                        {
                            self.printer
                                .term_out
                                .write_text(
                                    b"! TEX.POOL check sum doesn't have nine digits.",
                                );
                            self.printer.term_out.write_ln();
                            let mut t7 = take(&mut self.strings.pool_file);
                            let r8 = a_close(&mut t7);
                            self.strings.pool_file = t7;
                            r8;
                            ret = false;
                            return ret;
                        }
                        a = 10 * a + self.strings.xord[n as usize] as i32 - 48;
                        if k == 9 {
                            break 'l30;
                        }
                        k += 1;
                        n = self.strings.pool_file.cur;
                        self.strings.pool_file.get();
                    };
                    if a != 354103830 {
                        self.printer
                            .term_out
                            .write_text(b"! TEX.POOL doesn't match; TANGLE me again.");
                        self.printer.term_out.write_ln();
                        let mut t5 = take(&mut self.strings.pool_file);
                        let r6 = a_close(&mut t5);
                        self.strings.pool_file = t5;
                        r6;
                        ret = false;
                        return ret;
                    }
                    c = true;
                } else {
                    if (self.strings.xord[m as usize] as i32) < 48
                        || self.strings.xord[m as usize] as i32 > 57
                        || (self.strings.xord[n as usize] as i32) < 48
                        || self.strings.xord[n as usize] as i32 > 57
                    {
                        self.printer
                            .term_out
                            .write_text(
                                b"! TEX.POOL line doesn't begin with two digits.",
                            );
                        self.printer.term_out.write_ln();
                        let mut t9 = take(&mut self.strings.pool_file);
                        let r10 = a_close(&mut t9);
                        self.strings.pool_file = t9;
                        r10;
                        ret = false;
                        return ret;
                    }
                    l = self.strings.xord[m as usize] as i32 * 10
                        + self.strings.xord[n as usize] as i32 - 528;
                    if self.strings.pool_ptr + l + STRING_VACANCIES > POOL_SIZE {
                        self.printer
                            .term_out
                            .write_text(b"! You have to increase POOLSIZE.");
                        self.printer.term_out.write_ln();
                        let mut t11 = take(&mut self.strings.pool_file);
                        let r12 = a_close(&mut t11);
                        self.strings.pool_file = t11;
                        r12;
                        ret = false;
                        return ret;
                    }
                    for i13 in 1..=l {
                        k = i13;
                        if self.strings.pool_file.eoln() {
                            m = b' ';
                        } else {
                            m = self.strings.pool_file.cur;
                            self.strings.pool_file.get();
                        };
                        self.strings.str_pool[self.strings.pool_ptr.index()] = self
                            .strings
                            .xord[m as usize] as i32 as u8;
                        self.strings.pool_ptr += 1;
                    }
                    self.strings.pool_file.read_ln();
                    g = self.make_string();
                };
                if c {
                    break;
                }
            };
            let mut t14 = take(&mut self.strings.pool_file);
            let r15 = a_close(&mut t14);
            self.strings.pool_file = t14;
            r15;
            ret = true;
        } else {
            self.printer.term_out.write_text(b"! I can't read TEX.POOL.");
            self.printer.term_out.write_ln();
            let mut t16 = take(&mut self.strings.pool_file);
            let r17 = a_close(&mut t16);
            self.strings.pool_file = t16;
            r17;
            ret = false;
            return ret;
        };
        ret
    }
}
