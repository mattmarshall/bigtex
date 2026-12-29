// This crate is generated from a WEB program by //lean:web_to_rust, between
// prelude.rs and the program's own main function. Do not edit it.

#![forbid(unsafe_code)]
// The program keeps Pascal's shape: every variable is declared at the top of
// its routine and assigned before the compiler can see that it is used.
#![allow(unused_assignments, unused_mut, unused_variables, unused_labels, unused_parens)]
#![allow(dead_code, unreachable_code, path_statements, clippy::all)]
// What is translated from C keeps the names it has there, and its `while (1)`.
#![allow(non_snake_case, while_true)]
// e-TeX compares a 32-bit integer with the largest one, as its Pascal does.
#![allow(unused_comparisons)]

use pascal_rt::*;
pub use part_01_introduction::*;
pub use part_02_the_character_set::*;
pub use part_05_on_line_and_off_line_printing::*;
pub use part_06_reporting_errors::*;
pub use part_07_arithmetic_with_scaled_dimensions::*;
pub use part_08_packed_data::*;
pub use part_10_data_structures_for_boxes_and_their_friends::*;
pub use part_11_memory_layout::*;
pub use part_15_the_command_codes::*;
pub use part_16_the_semantic_nest::*;
pub use part_17_the_table_of_equivalents::*;
pub use part_19_saving_and_restoring_equivalents::*;
pub use part_20_token_lists::*;
pub use part_22_input_stacks_and_states::*;
pub use part_24_getting_the_next_token::*;
pub use part_25_expanding_the_next_token::*;
pub use part_26_basic_scanning_subroutines::*;
pub use part_27_building_token_lists::*;
pub use part_28_conditional_processing::*;
pub use part_29_file_names::*;
pub use part_30_font_metric_data::*;
pub use part_31_device_independent_file_format::*;
pub use part_32_shipping_pages_out::*;
pub use part_33_packaging::*;
pub use part_34_data_structures_for_math_mode::*;
pub use part_35_subroutines_for_math_mode::*;
pub use part_36_typesetting_math_formulas::*;
pub use part_37_alignment::*;
pub use part_38_breaking_paragraphs_into_lines::*;
pub use part_45_the_page_builder::*;
pub use part_47_building_boxes_and_lists::*;
pub use part_48_building_math_lists::*;
pub use part_49_mode_independent_processing::*;
pub use part_53_extensions::*;
pub const POOL: &[u8] = b"11buffer size\n09pool size\n17number of strings\n03???\n13m2d5c2l5x2v5i\n28End of file on the terminal!\n02! \n42(That makes 100 errors; please try again.)\n02? \n22You want to edit file \n09 at line \n60Type <return> to proceed, S to scroll future error messages,\n44R to run without stopping, Q to run quietly,\n23I to insert something, \n20E to edit your file,\n561 or ... or 9 to ignore the next 1 to 9 tokens of input,\n22H for help, X to quit.\n13OK, entering \n09batchmode\n11nonstopmode\n10scrollmode\n03...\n07insert>\n44I have just deleted some text, as you asked.\n48You can now delete more, or insert, or whatever.\n50Sorry, I don't know how to help in this situation.\n36Maybe you should try asking a human?\n42Sorry, I already gave what help I could...\n59An error might have occurred before I noticed any problems.\n45``If all else fails, read the instructions.''\n02 (\n14Emergency stop\n30TeX capacity exceeded, sorry [\n44If you really absolutely need more capacity,\n35you can ask a wizard to enlarge me.\n19This can't happen (\n59I'm broken. Please show this to someone who can fix can fix\n35I can't go on meeting you like this\n55One of your faux pas seems to have wounded me deeply...\n59in fact, I'm barely conscious. Please fix it and try again.\n12Interruption\n09You rang?\n58Try to insert an instruction for me (e.g., `I\\showlists'),\n43unless you just want to quit by typing `X'.\n16main memory size\n24AVAIL list clobbered at \n31Double-AVAIL list clobbered at \n24Doubly free location at \n12Bad flag at \n14New busy locs:\n05LINK(\n05INFO(\n02[]\n10CLOBBERED.\n04foul\n03fil\n06 plus \n07 minus \n03 []\n26Bad link, display aborted.\n04etc.\n18Unknown node type!\n05unset\n04box(\n02)x\n10, shifted \n09 columns)\n10, stretch \n09, shrink \n11, glue set \n02- \n03< -\n05rule(\n06insert\n15, natural size \n08; split(\n14); float cost \n04glue\n09nonscript\n05mskip\n02mu\n00\n08leaders \n04kern\n13 (for accent)\n05mkern\n04math\n02on\n03off\n13, surrounded \n11 (ligature \n08penalty \n13discretionary\n11 replacing \n04mark\n07vadjust\n08flushing\n07copying\n08vertical\n10horizontal\n12display math\n02no\n17internal vertical\n21restricted horizontal\n05 mode\n18semantic nest size\n04### \n17 entered at line \n10 (language\n10:hyphenmin\n18 (\\output routine)\n25### recent contributions:\n10prevdepth \n07ignored\n11, prevgraf \n05 line\n12spacefactor \n19, current language \n31this will begin denominator of:\n08lineskip\n12baselineskip\n07parskip\n16abovedisplayskip\n16belowdisplayskip\n21abovedisplayshortskip\n21belowdisplayshortskip\n08leftskip\n09rightskip\n07topskip\n12splittopskip\n07tabskip\n09spaceskip\n10xspaceskip\n11parfillskip\n10thinmuskip\n09medmuskip\n11thickmuskip\n25[unknown glue parameter!]\n04skip\n06muskip\n02pt\n06output\n08everypar\n09everymath\n12everydisplay\n09everyhbox\n09everyvbox\n08everyjob\n07everycr\n07errhelp\n04toks\n08parshape\n03box\n04void\n12current font\n08textfont\n10scriptfont\n16scriptscriptfont\n07catcode\n06lccode\n06uccode\n06sfcode\n08mathcode\n12pretolerance\n09tolerance\n11linepenalty\n13hyphenpenalty\n15exhyphenpenalty\n11clubpenalty\n12widowpenalty\n19displaywidowpenalty\n13brokenpenalty\n12binoppenalty\n10relpenalty\n17predisplaypenalty\n18postdisplaypenalty\n16interlinepenalty\n20doublehyphendemerits\n19finalhyphendemerits\n11adjdemerits\n03mag\n15delimiterfactor\n09looseness\n04time\n03day\n05month\n04year\n14showboxbreadth\n12showboxdepth\n08hbadness\n08vbadness\n07pausing\n13tracingonline\n13tracingmacros\n12tracingstats\n17tracingparagraphs\n12tracingpages\n13tracingoutput\n16tracinglostchars\n15tracingcommands\n15tracingrestores\n06uchyph\n13outputpenalty\n13maxdeadcycles\n09hangafter\n15floatingpenalty\n10globaldefs\n03fam\n10escapechar\n17defaulthyphenchar\n15defaultskewchar\n11endlinechar\n11newlinechar\n08language\n13lefthyphenmin\n14righthyphenmin\n14holdinginserts\n17errorcontextlines\n28[unknown integer parameter!]\n05count\n07delcode\n09parindent\n12mathsurround\n13lineskiplimit\n05hsize\n05vsize\n08maxdepth\n13splitmaxdepth\n11boxmaxdepth\n05hfuzz\n05vfuzz\n18delimitershortfall\n18nulldelimiterspace\n11scriptspace\n14predisplaysize\n12displaywidth\n13displayindent\n12overfullrule\n10hangindent\n07hoffset\n07voffset\n16emergencystretch\n26[unknown dimen parameter!]\n05dimen\n06EQUIV(\n12notexpanded:\n09hash size\n06csname\n09endcsname\n11IMPOSSIBLE.\n12NONEXISTENT.\n06accent\n07advance\n15afterassignment\n10aftergroup\n10begingroup\n04char\n09delimiter\n06divide\n08endgroup\n11expandafter\n04font\n09fontdimen\n06halign\n05hrule\n12ignorespaces\n10mathaccent\n08mathchar\n10mathchoice\n08multiply\n07noalign\n10noboundary\n08noexpand\n04omit\n07penalty\n08prevgraf\n07radical\n04read\n05relax\n06setbox\n03the\n06valign\n07vcenter\n05vrule\n09save size\n15grouping levels\n08curlevel\n09retaining\n09restoring\n05SAVE(\n28Incompatible magnification (\n02);\n36 the previous value will be retained\n58I can handle only one magnification ratio per job. So I've\n59reverted to the magnification you used earlier on this run.\n46Illegal magnification has been changed to 1000\n52The magnification ratio must be between 1 and 32768.\n04ETC.\n04BAD.\n02->\n22begin-group character \n20end-group character \n21math shift character \n26macro parameter character \n22superscript character \n20subscript character \n25end of alignment template\n12blank space \n11the letter \n14the character \n23[unknown command code!]\n02: \n08Runaway \n10definition\n08argument\n08preamble\n04text\n03<*>\n09<insert> \n06<read \n02l.\n11<argument> \n11<template> \n16<recently read> \n19<to be read again> \n16<inserted text> \n09<output> \n11<everypar> \n12<everymath> \n15<everydisplay> \n12<everyhbox> \n12<everyvbox> \n11<everyjob> \n10<everycr> \n07<mark> \n08<write> \n16input stack size\n05write\n48(interwoven alignment preambles are not allowed)\n17text input levels\n03par\n11Incomplete \n34; all text was ignored after line \n54A forbidden control sequence occurred in skipped text.\n59This kind of error happens when you say `\\if...' and forget\n59the matching `\\fi'. I've inserted a `\\fi'; this might work.\n53The file ended while I was skipping conditional text.\n10File ended\n32Forbidden control sequence found\n16 while scanning \n04 of \n46I suspect you have forgotten a `}', causing me\n41to read past where you wanted me to stop.\n49I'll try to recover; but if the error is serious,\n51you'd better type `E' or `X' now and fix your file.\n03use\n39Text line contains an invalid character\n53A funny symbol that I can't read has just been input.\n48Continue, and I'll forget that it ever happened.\n37(Please type a command or say `\\end')\n38*** (job aborted, no legal \\end found)\n02=>\n26Undefined control sequence\n47The control sequence at the end of the top line\n52of your error message was never \\def'ed. If you have\n55misspelled it (e.g., `\\hobx'), type `I' and the correct\n51spelling (e.g., `I\\hbox'). Otherwise just continue,\n45and I'll forget about whatever was undefined.\n08Missing \n09 inserted\n53The control sequence marked <to be read again> should\n42not appear between \\csname and \\endcsname.\n05input\n08endinput\n07topmark\n09firstmark\n07botmark\n14splitfirstmark\n12splitbotmark\n20parameter stack size\n12Argument of \n15 has an extra }\n58I've run across a `}' that doesn't seem to match anything.\n52For example, `\\def\\a#1{...}' and `\\a}' would produce\n54this error. If you simply proceed now, the `\\par' that\n52I've just inserted will cause me to report a runaway\n54argument that might be the root of the problem. But if\n57your `}' was spurious, just type `2' and it will go away.\n23Paragraph ended before \n13 was complete\n58I suspect you've forgotten a `}', causing me to apply this\n54control sequence to too much text. How can we recover?\n59My plan is to forget the whole thing and hope for the best.\n07Use of \n29 doesn't match its definition\n54If you say, e.g., `\\def\\a1{...}', then you must always\n52put `1' after `\\a', since control sequence names are\n52made up of letters only. The macro here has not been\n51followed by the required stuff, so I'm ignoring it.\n02<-\n18Missing { inserted\n52A left brace was mandatory here, so I've put one in.\n55You might want to delete and/or insert some corrections\n48so that I will find a matching right brace soon.\n54(If you're confused by all this, try typing `I}' now.)\n23Incompatible glue units\n52I'm going to assume that 1mu=1pt when they're mixed.\n31Missing number, treated as zero\n47A number should have been here; I inserted `0'.\n54(If you can't figure out why I needed to see a number,\n51look up `weird error' in the index to The TeXbook.)\n11spacefactor\n09prevdepth\n10deadcycles\n15insertpenalties\n02wd\n02ht\n02dp\n11lastpenalty\n08lastkern\n08lastskip\n11inputlineno\n07badness\n09Improper \n54You can refer to \\spacefactor only in horizontal mode;\n54you can refer to \\prevdepth only in vertical mode; and\n48neither of these is meaningful inside \\write. So\n52I'm forgetting what you said and using zero instead.\n15You can't use `\n08' after \n17Bad register code\n44A register number must be between 0 and 255.\n27I changed this one to zero.\n18Bad character code\n45A character number must be between 0 and 255.\n10Bad number\n51Since I expected to read a number between 0 and 15,\n12Bad mathchar\n46A mathchar number must be between 0 and 32767.\n18Bad delimiter code\n56A numeric delimiter code must be between 0 and 2^{27}-1.\n28Improper alphabetic constant\n56A one-character control sequence belongs after a ` mark.\n37So I'm essentially inserting \\0 here.\n14Number too big\n54I can only go up to 2147483647='17777777777=\"7FFFFFFF,\n42so I'm using that number instead of yours.\n04true\n25Illegal unit of measure (\n18replaced by filll)\n35I dddon't go any higher than filll.\n02em\n02ex\n12mu inserted)\n48The unit of measurement in math glue must be mu.\n51To recover gracefully from this error, it's best to\n52delete the erroneous units; e.g., type `2' to delete\n45two letters. (See Chapter 27 of The TeXbook.)\n02in\n02pc\n02cm\n02mm\n02bp\n02dd\n02cc\n02sp\n12pt inserted)\n49Dimensions can be in units of em, ex, in, pt, pc,\n50cm, mm, dd, cc, bp, or sp; but yours is a new one!\n59I'll assume that you meant to say pt, for printer's points.\n19Dimension too large\n50I can't work with sizes bigger than about 19 feet.\n46Continue and I'll use the largest value I can.\n04plus\n05minus\n05width\n06height\n05depth\n06number\n12romannumeral\n06string\n07meaning\n08fontname\n07jobname\n04 at \n60Where was the left brace? You said something like `\\def\\a}',\n43which I'm going to interpret as `\\def\\a{}'.\n32You already have nine parameters\n45I'm going to ignore the # sign you just used,\n38as well as the token that followed it.\n41Parameters must be numbered consecutively\n57I've inserted the digit you should have used after the #.\n36Type `1' to delete what you did use.\n42Illegal parameter number in definition of \n41You meant to type ## instead of #, right?\n56Or maybe a } was forgotten somewhere earlier, and things\n58are all screwed up? I'm going to assume that you meant ##.\n49*** (cannot \\read from terminal in nonstop modes)\n18File ended within \n33This \\read has unbalanced braces.\n02if\n05ifcat\n05ifnum\n05ifdim\n05ifodd\n07ifvmode\n07ifhmode\n07ifmmode\n07ifinner\n06ifvoid\n06ifhbox\n06ifvbox\n03ifx\n05ifeof\n06iftrue\n07iffalse\n06ifcase\n02fi\n02or\n04else\n06Extra \n44I'm ignoring this; it doesn't match any \\if.\n06{true}\n07{false}\n23Missing = inserted for \n48I was expecting to see `<', `=', or `>'. Didn't.\n06{case \n10TeXinputs:\n09TeXfonts:\n04.fmt\n15input file name\n19I can't find file `\n23I can't write on file `\n02'.\n04.tex\n43(Press Enter to retry, or Control-D to exit\n29; default file extension is `\n20Please type another \n45*** (job aborted, file error in nonstop mode)\n04.dvi\n20file name for output\n06texput\n04.log\n02**\n20transcript file name\n02  \n02./\n08nullfont\n05Font \n08 scaled \n36 not loadable: Bad metric (TFM) file\n42 not loadable: Metric (TFM) file not found\n50I wasn't able to read the size data for this font,\n40so I will ignore the font specification.\n48[Wizards can fix TFM files using TFtoPL/PLtoTF.]\n46You might try inserting a different font spec;\n57e.g., type `I\\font<same font id>=<substitute font name>'.\n04.tfm\n33 not loaded: Not enough room left\n52I'm afraid I won't be able to make use of this font,\n55because my memory for character-size data is too small.\n51If you're really stuck, ask a wizard to enlarge me.\n58Or maybe try `I\\font<same font id>=<name of loaded font>'.\n23Missing font identifier\n42I was looking for a control sequence whose\n42current meaning has been defined by \\font.\n10 has only \n21 fontdimen parameters\n51To increase the number of font parameters, you must\n53use \\fontdimen immediately after the \\font is loaded.\n11font memory\n31Missing character: There is no \n09 in font \n12 TeX output \n08vlistout\n31Completed box being shipped out\n21Memory usage before: \n08 after: \n19; still untouched: \n31Huge page cannot be shipped out\n50The page just created is more than 18 feet tall or\n58more than 18 feet wide, so I suspect something went wrong.\n35The following box has been deleted:\n19No pages of output.\n18Output written on \n05 page\n02, \n08 bytes).\n02to\n06spread\n09Underfull\n05Loose\n16 \\hbox (badness \n38) has occurred while \\output is active\n24) in paragraph at lines \n24) in alignment at lines \n02--\n19) detected at line \n16Overfull \\hbox (\n11pt too wide\n21Tight \\hbox (badness \n05vpack\n16 \\vbox (badness \n16Overfull \\vbox (\n11pt too high\n21Tight \\vbox (badness \n02{}\n12displaystyle\n09textstyle\n11scriptstyle\n17scriptscriptstyle\n14Unknown style!\n07mathord\n06mathop\n07mathbin\n07mathrel\n08mathopen\n09mathclose\n09mathpunct\n09mathinner\n08overline\n09underline\n04left\n05right\n06limits\n08nolimits\n20fraction, thickness \n09= default\n17, left-delimiter \n18, right-delimiter \n25 is undefined (character \n54Somewhere in the math formula just ended, you used the\n60stated character from an undefined font family. For example,\n58plain TeX doesn't allow \\it or \\sl in subscripts. Proceed,\n52and I'll try to forget that I needed that character.\n06mlist1\n06mlist2\n06mlist3\n640234000122*4000133**3**344*0400400*000000234000111*1111112341011\n06mlist4\n12 inside $$'s\n53Displays can use special alignments (like \\eqalignno)\n57only if nothing but the alignment itself is between $$'s.\n58So I've deleted the formulas that preceded this alignment.\n04span\n02cr\n04crcr\n11endtemplate\n24alignment tab character \n40Missing # inserted in alignment preamble\n50There should be exactly one # between &'s, when an\n56\\halign or \\valign is being set up. In this case you had\n47none, so I've put one in; maybe that will work.\n29Only one # is allowed per tab\n49more than one, so I'm ignoring all but the first.\n04endv\n40Extra alignment tab has been changed to \n52You have given more \\span or & marks than there were\n58in the preamble to the \\halign or \\valign now in progress.\n50So I'll assume that you meant to type \\cr instead.\n09256 spans\n06align1\n06align0\n44Infinite glue shrinkage found in a paragraph\n52The paragraph just ended includes some glue that has\n54infinite shrinkability, e.g., `\\hskip 0pt minus 1fil'.\n54Such glue doesn't belong there---it allows a paragraph\n59of any length to fit on one line. But it's safe to proceed,\n55since the offensive shrinkability has been made finite.\n05disc1\n05disc2\n02@@\n07: line \n03 t=\n06 -> @@\n07 via @@\n03 b=\n03 p=\n03 d=\n10@firstpass\n11@secondpass\n14@emergencypass\n09paragraph\n05disc3\n05disc4\n13line breaking\n05HYPH(\n11hyphenation\n16 will be flushed\n48Hyphenation exceptions must contain only letters\n51and hyphens. But continue; I'll forgive and forget.\n12Not a letter\n50Letters in \\hyphenation words must have \\lccode>0.\n47Proceed; I'll ignore the character I just read.\n20exception dictionary\n18pattern memory ops\n31pattern memory ops per language\n14pattern memory\n13Too late for \n08patterns\n53All patterns must be given before typesetting begins.\n04Bad \n17(See Appendix H.)\n09Nonletter\n17Duplicate pattern\n07pruning\n09vertbreak\n48Infinite glue shrinkage found in box being split\n52The box you are \\vsplitting contains some infinitely\n57shrinkable glue, e.g., `\\vss' or `\\vskip 0pt minus 1fil'.\n59Such glue doesn't belong there; but you can safely proceed,\n06vsplit\n09 needs a \n04vbox\n44The box you are trying to split is an \\hbox.\n49I can't split such a box, so I'll leave it alone.\n08pagegoal\n09pagetotal\n11pagestretch\n14pagefilstretch\n15pagefillstretch\n16pagefilllstretch\n10pageshrink\n09pagedepth\n04fill\n05filll\n17### current page:\n28 (held over for next output)\n13total height \n13 goal height \n06 adds \n03, #\n12 might split\n15%% goal height=\n12, max depth=\n38Insertions can only be added to a vbox\n40Tut tut: You're trying to \\insert into a\n41\\box register that now contains an \\hbox.\n47Proceed, and I'll discard its present contents.\n04page\n45Infinite glue shrinkage found on current page\n52The page about to be output contains some infinitely\n03 g=\n03 c=\n38Infinite glue shrinkage inserted from \n53The correction glue for page breaking with insertions\n52must have finite shrinkability. But you may proceed,\n07% split\n04 to \n15255 is not void\n53You shouldn't use \\box255 except in \\output routines.\n14Output loop---\n24 consecutive dead cycles\n57I've concluded that your \\output is awry; it never does a\n55\\shipout, so I'm shipping \\box255 out myself. Next time\n58increase \\maxdeadcycles if you want me to be more patient!\n25Unbalanced output routine\n58Your sneaky output routine has problematic {'s and/or }'s.\n41I can't handle that very well; good luck.\n33Output routine didn't use all of \n43Your \\output commands should empty \\box255,\n34e.g., by saying `\\shipout\\box255'.\n43Proceed; I'll discard its present contents.\n18Missing $ inserted\n56I've inserted a begin-math/end-math symbol since I think\n48you left one out. Proceed, with fingers crossed.\n05' in \n50Sorry, but I'm not programmed to handle this case;\n45I'll just pretend that you didn't ask for it.\n49If you're in the wrong mode, you might be able to\n58return to the right one by typing `I}' or `I$' or `I\\par'.\n03end\n04dump\n05hskip\n04hfil\n05hfill\n03hss\n07hfilneg\n05vskip\n04vfil\n05vfill\n03vss\n07vfilneg\n52I've inserted something that you may have forgotten.\n32(See the <inserted text> above.)\n48With luck, this will get me unwedged. But if you\n55really didn't forget anything, try typing `2' now; then\n56my insertion and my current dilemma will both disappear.\n06right.\n58Things are pretty mixed up, but I think the worst is over.\n12Too many }'s\n42You've closed more groups than you opened.\n51Such booboos are generally harmless, so keep going.\n10rightbrace\n22Extra }, or forgotten \n58I've deleted a group-closing symbol because it seems to be\n59spurious, as in `$x}$'. But perhaps the } is legitimate and\n59you forgot something else, as in `\\hbox{$x}'. In such cases\n58the way to recover is to insert both the forgotten and the\n40deleted material, e.g., by typing `I$}'.\n08moveleft\n09moveright\n05raise\n05lower\n04copy\n07lastbox\n04vtop\n04hbox\n07shipout\n07leaders\n08cleaders\n08xleaders\n35Leaders not followed by proper glue\n56You should say `\\leaders <box or rule><hskip or vskip>'.\n50I found the <box or rule>, but there's no suitable\n48<hskip or vskip>, so I'm ignoring these leaders.\n34Sorry; this \\lastbox will be void.\n58Sorry...I usually can't take things from the current page.\n37This \\lastbox will therefore be void.\n21Missing `to' inserted\n48I'm working on `\\vsplit<box number> to <dimen>';\n31will look for the <dimen> next.\n31A <box> was supposed to be here\n57I was expecting to see \\hbox or \\vbox or \\copy or \\box or\n59something like that. So you might find something missing in\n53your output. But keep trying; you can fix this later.\n06indent\n08noindent\n26' here except with leaders\n52To put a horizontal rule in an hbox or an alignment,\n56you should use \\leaders or \\hrulefill (see The TeXbook).\n10You can't \n45I'm changing to \\insert0; box 255 is special.\n32Try `I\\vskip-\\lastskip' instead.\n31Try `I\\kern-\\lastkern' instead.\n46Perhaps you can make the output routine do it.\n09unpenalty\n06unkern\n06unskip\n06unhbox\n07unhcopy\n06unvbox\n07unvcopy\n34Incompatible list can't be unboxed\n35Sorry, Pandora. (You sneaky devil.)\n58I refuse to unbox an \\hbox in vertical mode or vice versa.\n40And I can't open any boxes in math mode.\n13Illegal math \n54Sorry: The third part of a discretionary break must be\n57empty, in math formulas. I had to delete your third part.\n30Discretionary list is too long\n50Wow---I never thought anybody would tweak me here.\n56You can't seriously need such a huge discretionary list?\n27Improper discretionary list\n54Discretionary lists must contain only boxes and kerns.\n53The following discretionary sublist has been deleted:\n18Missing } inserted\n45I've put in what seems to be necessary to fix\n44the current column of the current alignment.\n43Try to go on, since this might almost work.\n10Misplaced \n55I can't figure out why you would want to use a tab mark\n50here. If you just want an ampersand, the remedy is\n52simple: Just type `I\\&' now. But if some right brace\n52up above has ended a previous alignment prematurely,\n52you're probably due for more error messages, and you\n57might try typing `S' now just to see what is salvageable.\n57or \\cr or \\span just now. If something like a right brace\n46I expect to see \\noalign only after the \\cr of\n49an alignment. Proceed, and I'll ignore this case.\n56I expect to see \\omit only after tab marks or the \\cr of\n53I'm guessing that you meant to end an alignment here.\n50I'm ignoring this, since I wasn't doing a \\csname.\n04eqno\n05leqno\n13displaylimits\n42Limit controls must follow a math operator\n57I'm ignoring this misplaced \\limits or \\nolimits command.\n30Missing delimiter (. inserted)\n52I was expecting to see something like `(' or `\\{' or\n55`\\}' here. If you typed, e.g., `{' instead of `\\{', you\n57should probably delete the `{' by typing `1' now, so that\n52braces don't get unbalanced. Otherwise just proceed.\n54Acceptable delimiters are characters whose \\delcode is\n58nonnegative, or you can use `\\delimiter <delimiter code>'.\n11Please use \n25 for accents in math mode\n55I'm changing \\accent to \\mathaccent here; wish me luck.\n59(Accents are not the same in formulas as they are in text.)\n18Double superscript\n43I treat `x^1^2' essentially like `x^1{}^2'.\n16Double subscript\n43I treat `x_1_2' essentially like `x_1{}_2'.\n05above\n04over\n04atop\n15abovewithdelims\n14overwithdelims\n14atopwithdelims\n35Ambiguous; you need another { and }\n55I'm ignoring this fraction specification, since I don't\n52know whether a construction like `x \\over y \\over z'\n53means `{x \\over y} \\over z' or `x \\over {y \\over z}'.\n49I'm ignoring a \\right that had no matching \\left.\n47Math formula deleted: Insufficient symbol fonts\n50Sorry, but I can't typeset math unless \\textfont 2\n50and \\scriptfont 2 and \\scriptscriptfont 2 have all\n50the \\fontdimen values needed in math symbol fonts.\n50Math formula deleted: Insufficient extension fonts\n50Sorry, but I can't typeset math unless \\textfont 3\n50and \\scriptfont 3 and \\scriptscriptfont 3 have all\n53the \\fontdimen values needed in math extension fonts.\n31Display math should end with $$\n59The `$' that I just saw supposedly matches a previous `$$'.\n49So I shall assume that you typed `$$' both times.\n07display\n19Missing $$ inserted\n04long\n05outer\n06global\n03def\n04gdef\n04edef\n04xdef\n06prefix\n29You can't use a prefix with `\n55I'll pretend you didn't say \\long or \\outer or \\global.\n06' or `\n08' with `\n49I'll pretend you didn't say \\long or \\outer here.\n33Missing control sequence inserted\n52Please don't say `\\def cs{...}', say `\\def\\cs{...}'.\n59I've inserted an inaccessible control sequence so that your\n60definition will be completed without mixing me up too badly.\n53You can recover graciously from this error, if you're\n42careful; see exercise 27.2 in The TeXbook.\n12inaccessible\n03let\n09futurelet\n07chardef\n11mathchardef\n08countdef\n08dimendef\n07skipdef\n09muskipdef\n07toksdef\n44You should have said `\\read<number> to \\cs'.\n34I'm going to look for the \\cs now.\n14Invalid code (\n29), should be in the range 0..\n21), should be at most \n54I'm going to use 0 instead of that illegal code value.\n02by\n19Arithmetic overflow\n50I can't carry out that multiplication or division,\n33since the result is out of range.\n55I'm forgetting what you said and not changing anything.\n57Sorry, \\setbox is not allowed after \\halign in a display,\n45or between \\accent and an accented character.\n16Bad space factor\n47I allow only values in the range 1..32767 here.\n37I allow only nonnegative values here.\n37Patterns can be loaded only by INITEX\n10hyphenchar\n08skewchar\n04FONT\n02at\n06scaled\n20Improper `at' size (\n21pt), replaced by 10pt\n50I can only handle fonts at positive sizes that are\n56less than 2048pt, so I've changed what you said to 10pt.\n12select font \n13errorstopmode\n06openin\n07closein\n07message\n10errmessage\n31(That was another \\errmessage.)\n50This error message was generated by an \\errmessage\n43command, so I can't give any explicit help.\n54Pretend that you're Hercule Poirot: Examine all clues,\n41and deduce the truth by order and method.\n09lowercase\n09uppercase\n04show\n07showbox\n07showthe\n09showlists\n57This isn't an error message; I'm just \\showing something.\n46Type `I\\show...' to show more (e.g., \\show\\cs,\n43\\showthe\\count10, \\showbox255, \\showlists).\n54And type `I\\tracingonline=1\\show...' to show boxes and\n57lists on your terminal as well as in the transcript file.\n02> \n09undefined\n05macro\n10long macro\n11outer macro\n17outer endtemplate\n06> \\box\n02OK\n26 (see the transcript file)\n09 (INITEX)\n29You can't dump inside a group\n24`{...\\dump}' is a no-no.\n25 strings of total length \n43 memory locations dumped; current usage is \n30 multiletter control sequences\n24 words of font info for \n15 preloaded font\n05\\font\n22 hyphenation exception\n27Hyphenation trie of length \n05 has \n03 op\n08 out of \n14 for language \n19 (preloaded format=\n16format file name\n26Beginning to dump on file \n22Transcript written on \n02 )\n13end occurred \n24inside a group at level \n05when \n09 on line \n16 was incomplete)\n52(see the transcript file for additional information)\n35(\\dump is performed only by INITEX)\n21debug # (-1 to exit):\n07openout\n08closeout\n07special\n09immediate\n11setlanguage\n20[unknown extension!]\n04ext1\n12 (hyphenmin \n08whatsit?\n04ext2\n04ext3\n08endwrite\n24Unbalanced write command\n59On this page there's a \\write with fewer real {'s than }'s.\n04ext4\n16output file name\n*354103830\n";
#[derive(Clone, Copy)]
pub struct TwoHalves {
    pub bytes: [u8; 8],
}
impl TwoHalves {
    pub fn rh(&self) -> i32 {
        get_i32(&self.bytes, 0)
    }
    pub fn set_rh(&mut self, v: i32) {
        put_i32(&mut self.bytes, 0, v);
    }
    pub fn lh(&self) -> i32 {
        get_i32(&self.bytes, 4)
    }
    pub fn set_lh(&mut self, v: i32) {
        put_i32(&mut self.bytes, 4, v);
    }
    pub fn b0(&self) -> i32 {
        get_u16(&self.bytes, 4)
    }
    pub fn set_b0(&mut self, v: i32) {
        put_u16(&mut self.bytes, 4, v);
    }
    pub fn b1(&self) -> i32 {
        get_u16(&self.bytes, 6)
    }
    pub fn set_b1(&mut self, v: i32) {
        put_u16(&mut self.bytes, 6, v);
    }
}
impl Zero for TwoHalves {
    fn zero() -> Self {
        TwoHalves { bytes: zero() }
    }
}
impl Item for TwoHalves {
    fn size() -> usize {
        8
    }
    fn load(b: &[u8]) -> Self {
        TwoHalves { bytes: bytes(b) }
    }
    fn save(&self, b: &mut [u8]) {
        b.copy_from_slice(&self.bytes);
    }
}
#[derive(Clone, Copy)]
pub struct FourQuarters {
    pub bytes: [u8; 8],
}
impl FourQuarters {
    pub fn b0(&self) -> i32 {
        get_u16(&self.bytes, 0)
    }
    pub fn set_b0(&mut self, v: i32) {
        put_u16(&mut self.bytes, 0, v);
    }
    pub fn b1(&self) -> i32 {
        get_u16(&self.bytes, 2)
    }
    pub fn set_b1(&mut self, v: i32) {
        put_u16(&mut self.bytes, 2, v);
    }
    pub fn b2(&self) -> i32 {
        get_u16(&self.bytes, 4)
    }
    pub fn set_b2(&mut self, v: i32) {
        put_u16(&mut self.bytes, 4, v);
    }
    pub fn b3(&self) -> i32 {
        get_u16(&self.bytes, 6)
    }
    pub fn set_b3(&mut self, v: i32) {
        put_u16(&mut self.bytes, 6, v);
    }
}
impl Zero for FourQuarters {
    fn zero() -> Self {
        FourQuarters { bytes: zero() }
    }
}
impl Item for FourQuarters {
    fn size() -> usize {
        8
    }
    fn load(b: &[u8]) -> Self {
        FourQuarters { bytes: bytes(b) }
    }
    fn save(&self, b: &mut [u8]) {
        b.copy_from_slice(&self.bytes);
    }
}
#[derive(Clone, Copy)]
pub struct MemoryWord {
    pub bytes: [u8; 8],
}
impl MemoryWord {
    pub fn int(&self) -> i32 {
        get_i32(&self.bytes, 0)
    }
    pub fn set_int(&mut self, v: i32) {
        put_i32(&mut self.bytes, 0, v);
    }
    pub fn gr(&self) -> f64 {
        get_f64(&self.bytes, 0)
    }
    pub fn set_gr(&mut self, v: f64) {
        put_f64(&mut self.bytes, 0, v);
    }
    pub fn hh(&self) -> TwoHalves {
        get_item(&self.bytes, 0)
    }
    pub fn set_hh(&mut self, v: TwoHalves) {
        put_item(&mut self.bytes, 0, &v);
    }
    pub fn hh_rh(&self) -> i32 {
        get_i32(&self.bytes, 0)
    }
    pub fn set_hh_rh(&mut self, v: i32) {
        put_i32(&mut self.bytes, 0, v);
    }
    pub fn hh_lh(&self) -> i32 {
        get_i32(&self.bytes, 4)
    }
    pub fn set_hh_lh(&mut self, v: i32) {
        put_i32(&mut self.bytes, 4, v);
    }
    pub fn hh_b0(&self) -> i32 {
        get_u16(&self.bytes, 4)
    }
    pub fn set_hh_b0(&mut self, v: i32) {
        put_u16(&mut self.bytes, 4, v);
    }
    pub fn hh_b1(&self) -> i32 {
        get_u16(&self.bytes, 6)
    }
    pub fn set_hh_b1(&mut self, v: i32) {
        put_u16(&mut self.bytes, 6, v);
    }
    pub fn qqqq(&self) -> FourQuarters {
        get_item(&self.bytes, 0)
    }
    pub fn set_qqqq(&mut self, v: FourQuarters) {
        put_item(&mut self.bytes, 0, &v);
    }
    pub fn qqqq_b0(&self) -> i32 {
        get_u16(&self.bytes, 0)
    }
    pub fn set_qqqq_b0(&mut self, v: i32) {
        put_u16(&mut self.bytes, 0, v);
    }
    pub fn qqqq_b1(&self) -> i32 {
        get_u16(&self.bytes, 2)
    }
    pub fn set_qqqq_b1(&mut self, v: i32) {
        put_u16(&mut self.bytes, 2, v);
    }
    pub fn qqqq_b2(&self) -> i32 {
        get_u16(&self.bytes, 4)
    }
    pub fn set_qqqq_b2(&mut self, v: i32) {
        put_u16(&mut self.bytes, 4, v);
    }
    pub fn qqqq_b3(&self) -> i32 {
        get_u16(&self.bytes, 6)
    }
    pub fn set_qqqq_b3(&mut self, v: i32) {
        put_u16(&mut self.bytes, 6, v);
    }
}
impl Zero for MemoryWord {
    fn zero() -> Self {
        MemoryWord { bytes: zero() }
    }
}
impl Item for MemoryWord {
    fn size() -> usize {
        8
    }
    fn load(b: &[u8]) -> Self {
        MemoryWord { bytes: bytes(b) }
    }
    fn save(&self, b: &mut [u8]) {
        b.copy_from_slice(&self.bytes);
    }
}
#[derive(Clone, Copy)]
pub struct ListStateRecord {
    pub mode_field: i32,
    pub head_field: i32,
    pub tail_field: i32,
    pub pg_field: i32,
    pub ml_field: i32,
    pub aux_field: MemoryWord,
}
impl Zero for ListStateRecord {
    fn zero() -> Self {
        ListStateRecord {
            mode_field: 0,
            head_field: 0,
            tail_field: 0,
            pg_field: 0,
            ml_field: 0,
            aux_field: zero(),
        }
    }
}
#[derive(Clone, Copy)]
pub struct InStateRecord {
    pub state_field: i32,
    pub index_field: i32,
    pub start_field: i32,
    pub loc_field: i32,
    pub limit_field: i32,
    pub name_field: i32,
}
impl Zero for InStateRecord {
    fn zero() -> Self {
        InStateRecord {
            state_field: 0,
            index_field: 0,
            start_field: 0,
            loc_field: 0,
            limit_field: 0,
            name_field: 0,
        }
    }
}
pub trait External {
    fn missing(&mut self, routine: &str) -> !;
    fn find_input(&mut self) -> bool {
        self.missing("find_input")
    }
    fn find_font(&mut self) -> bool {
        self.missing("find_font")
    }
    fn find_format(&mut self) -> bool {
        self.missing("find_format")
    }
    fn date_and_time(&mut self, t: &mut i32, d: &mut i32, m: &mut i32, y: &mut i32) {
        self.missing("date_and_time")
    }
}
pub struct Tex {
    pub output: TextFile,
    /// Is some “constant” wrong?
    ///
    /// §13
    pub bad: i32,
    /// Was the file found in the current directory?
    ///
    /// §17
    pub name_is_local: bool,
    /// Specifies conversion of input characters.
    ///
    /// §23
    pub xord: Box<[u8]>,
    /// Specifies conversion of output characters.
    ///
    /// §23
    pub xchr: Box<[u8]>,
    /// On some systems this may be a `record` variable.
    ///
    /// §29
    pub name_of_file: Box<[u8]>,
    /// This many characters are actually relevant in `name_of_file` (the rest are blank).
    ///
    /// §29
    pub name_length: i32,
    /// Lines of characters being read.
    ///
    /// §33
    pub buffer: Box<[u8]>,
    /// The first unused position in `buffer`.
    ///
    /// §33
    pub first: i32,
    /// End of the line just input to `buffer`.
    ///
    /// §33
    pub last: i32,
    /// Largest index used in `buffer`.
    ///
    /// §33
    pub max_buf_stack: i32,
    /// The terminal as an input file.
    ///
    /// §35
    pub term_in: TextFile,
    /// The terminal as an output file.
    ///
    /// §35
    pub term_out: TextFile,
    /// The characters.
    ///
    /// §42
    pub str_pool: Box<[u8]>,
    /// The starting pointers.
    ///
    /// §42
    pub str_start: Box<[i32]>,
    /// First unused position in `str_pool`.
    ///
    /// §42
    pub pool_ptr: i32,
    /// Number of the current string being created.
    ///
    /// §42
    pub str_ptr: i32,
    /// The starting value of `pool_ptr`.
    ///
    /// §42
    pub init_pool_ptr: i32,
    /// The starting value of `str_ptr`.
    ///
    /// §42
    pub init_str_ptr: i32,
    /// The string-pool file output by `TANGLE`.
    ///
    /// §53
    pub pool_file: TextFile,
    /// Transcript of TeX session.
    ///
    /// §57
    pub log_file: TextFile,
    /// Where to print a message.
    ///
    /// §57
    pub selector: i32,
    /// Digits in a number being output.
    ///
    /// §57
    pub dig: Box<[u8]>,
    /// The number of characters recently printed.
    ///
    /// §57
    pub tally: i32,
    /// The number of characters on the current terminal line.
    ///
    /// §57
    pub term_offset: i32,
    /// The number of characters on the current file line.
    ///
    /// §57
    pub file_offset: i32,
    /// Circular buffer for pseudoprinting.
    ///
    /// §57
    pub trick_buf: Box<[u8]>,
    /// Threshold for pseudoprinting, explained later.
    ///
    /// §57
    pub trick_count: i32,
    /// Another variable for pseudoprinting.
    ///
    /// §57
    pub first_count: i32,
    /// Current level of interaction.
    ///
    /// §76
    pub interaction: i32,
    /// Is it safe for `error` to call `get_token`?
    ///
    /// §79
    pub deletions_allowed: bool,
    /// Is it safe to do a `\setbox` assignment?
    ///
    /// §79
    pub set_box_allowed: bool,
    /// Has the source input been clean so far?
    ///
    /// §79
    pub history: i32,
    /// The number of scrolled errors since the last paragraph ended.
    ///
    /// §79
    pub error_count: i32,
    /// Helps for the next `error`.
    ///
    /// §82
    pub help_line: Box<[i32]>,
    /// The number of help lines present.
    ///
    /// §82
    pub help_ptr: i32,
    /// Should the `err_help` list be shown?
    ///
    /// §82
    pub use_err_help: bool,
    /// Should TeX pause for instructions?
    ///
    /// §99
    pub interrupt: i32,
    /// Should interrupts be observed?
    ///
    /// §99
    pub ok_to_interrupt: bool,
    /// Has arithmetic overflow occurred recently?
    ///
    /// §107
    pub arith_error: bool,
    /// Amount subtracted to get an exact division.
    ///
    /// §107
    pub remainder: i32,
    /// A pointer variable for occasional emergency use.
    ///
    /// §118
    pub temp_ptr: i32,
    /// The big dynamic storage area.
    ///
    /// §119
    pub mem: Box<[MemoryWord]>,
    /// The largest location of variable-size memory in use.
    ///
    /// §119
    pub lo_mem_max: i32,
    /// The smallest location of one-word memory in use.
    ///
    /// §119
    pub hi_mem_min: i32,
    /// How much memory is in use.
    ///
    /// §120
    pub var_used: i32,
    /// How much memory is in use.
    ///
    /// §120
    pub dyn_used: i32,
    /// Head of the list of available one-word nodes.
    ///
    /// §121
    pub avail: i32,
    /// The last one-word node used in `mem`.
    ///
    /// §121
    pub mem_end: i32,
    /// Points to some node in the list of empties.
    ///
    /// §127
    pub rover: i32,
    /// An internal font number.
    ///
    /// §176
    pub font_in_short_display: i32,
    /// Maximum nesting depth in box displays.
    ///
    /// §184
    pub depth_threshold: i32,
    /// Maximum number of items shown at the same list level.
    ///
    /// §184
    pub breadth_max: i32,
    /// §216
    pub nest: Box<[ListStateRecord]>,
    /// First unused location of `nest`.
    ///
    /// §216
    pub nest_ptr: i32,
    /// Maximum of `nest_ptr` when pushing.
    ///
    /// §216
    pub max_nest_stack: i32,
    /// The “top” semantic state.
    ///
    /// §216
    pub cur_list: ListStateRecord,
    /// Most recent mode shown by `\tracingcommands`.
    ///
    /// §216
    pub shown_mode: i32,
    /// §249
    pub old_setting: i32,
    /// Date and time supplied by external system.
    ///
    /// §249
    pub sys_time: i32,
    /// Date and time supplied by external system.
    ///
    /// §249
    pub sys_day: i32,
    /// Date and time supplied by external system.
    ///
    /// §249
    pub sys_month: i32,
    /// Date and time supplied by external system.
    ///
    /// §249
    pub sys_year: i32,
    /// §256
    pub eqtb: Box<[MemoryWord]>,
    /// §256
    pub xeq_level: Box<[u16]>,
    /// The hash table.
    ///
    /// §259
    pub hash: Box<[TwoHalves]>,
    /// Allocation pointer for `hash`.
    ///
    /// §259
    pub hash_used: i32,
    /// Are new identifiers legal?
    ///
    /// §259
    pub no_new_control_sequence: bool,
    /// Total number of known identifiers.
    ///
    /// §259
    pub cs_count: i32,
    /// §274
    pub save_stack: Box<[MemoryWord]>,
    /// First unused entry on `save_stack`.
    ///
    /// §274
    pub save_ptr: i32,
    /// Maximum usage of save stack.
    ///
    /// §274
    pub max_save_stack: i32,
    /// Current nesting level for groups.
    ///
    /// §274
    pub cur_level: i32,
    /// Current group type.
    ///
    /// §274
    pub cur_group: i32,
    /// Where the current level begins.
    ///
    /// §274
    pub cur_boundary: i32,
    /// If nonzero, this magnification should be used henceforth.
    ///
    /// §289
    pub mag_set: i32,
    /// Current command set by `get_next`.
    ///
    /// §300
    pub cur_cmd: i32,
    /// Operand of current command.
    ///
    /// §300
    pub cur_chr: i32,
    /// Control sequence found here, zero if none found.
    ///
    /// §300
    pub cur_cs: i32,
    /// Packed representative of `cur_cmd` and `cur_chr`.
    ///
    /// §300
    pub cur_tok: i32,
    /// §304
    pub input_stack: Box<[InStateRecord]>,
    /// First unused location of `input_stack`.
    ///
    /// §304
    pub input_ptr: i32,
    /// Largest value of `input_ptr` when pushing.
    ///
    /// §304
    pub max_in_stack: i32,
    /// The “top” input state, according to convention (1).
    ///
    /// §304
    pub cur_input: InStateRecord,
    /// The number of lines in the buffer, less one.
    ///
    /// §307
    pub in_open: i32,
    /// The number of open text files.
    ///
    /// §307
    pub open_parens: i32,
    /// §307
    pub input_file: Box<[TextFile]>,
    /// Current line number in the current source file.
    ///
    /// §307
    pub line: i32,
    /// §307
    pub line_stack: Box<[i32]>,
    /// Can a subfile end now?
    ///
    /// §308
    pub scanner_status: i32,
    /// Identifier relevant to non-`normal` scanner status.
    ///
    /// §308
    pub warning_index: i32,
    /// Reference count of token list being defined.
    ///
    /// §308
    pub def_ref: i32,
    /// Token list pointers for parameters.
    ///
    /// §311
    pub param_stack: Box<[i32]>,
    /// First unused entry in `param_stack`.
    ///
    /// §311
    pub param_ptr: i32,
    /// Largest value of `param_ptr`, will be `<=param_size+9`.
    ///
    /// §311
    pub max_param_stack: i32,
    /// Group level with respect to current alignment.
    ///
    /// §312
    pub align_state: i32,
    /// Shallowest level shown by `show_context`.
    ///
    /// §313
    pub base_ptr: i32,
    /// Location of ‘`\par`’ in `eqtb`.
    ///
    /// §336
    pub par_loc: i32,
    /// Token representing ‘`\par`’.
    ///
    /// §336
    pub par_token: i32,
    /// Should the next `\input` be aborted early?
    ///
    /// §364
    pub force_eof: bool,
    /// Token lists for marks.
    ///
    /// §385
    pub cur_mark: Box<[i32]>,
    /// Governs the acceptance of `\par`.
    ///
    /// §390
    pub long_state: i32,
    /// Arguments supplied to a macro.
    ///
    /// §391
    pub pstack: Box<[i32]>,
    /// Value returned by numeric scanners.
    ///
    /// §413
    pub cur_val: i32,
    /// The “level” of this value.
    ///
    /// §413
    pub cur_val_level: i32,
    /// `scan_int` sets this to 8, 10, 16, or zero.
    ///
    /// §441
    pub radix: i32,
    /// Order of infinity found by `scan_dimen`.
    ///
    /// §450
    pub cur_order: i32,
    /// Used for `\read`.
    ///
    /// §483
    pub read_file: Box<[TextFile]>,
    /// State of `read_file[n]`.
    ///
    /// §483
    pub read_open: Box<[u8]>,
    /// Top of the condition stack.
    ///
    /// §492
    pub cond_ptr: i32,
    /// Upper bound on `fi_or_else` codes.
    ///
    /// §492
    pub if_limit: i32,
    /// Type of conditional being worked on.
    ///
    /// §492
    pub cur_if: i32,
    /// Line where that conditional began.
    ///
    /// §492
    pub if_line: i32,
    /// Skipping began here.
    ///
    /// §496
    pub skip_line: i32,
    /// Name of file just scanned.
    ///
    /// §515
    pub cur_name: i32,
    /// File area just scanned, or `""`.
    ///
    /// §515
    pub cur_area: i32,
    /// File extension just scanned, or `""`.
    ///
    /// §515
    pub cur_ext: i32,
    /// The most recent ‘`/`’, if any.
    ///
    /// §516
    pub area_delimiter: i32,
    /// The most recent ‘`.`’, if any.
    ///
    /// §516
    pub ext_delimiter: i32,
    /// Are we between quotes?
    ///
    /// §516
    pub quoted_filename: bool,
    /// Does a space end the name?
    ///
    /// §516
    pub stop_at_space: bool,
    /// §523
    pub tex_format_default: Box<[u8]>,
    /// Is a file name being scanned?
    ///
    /// §530
    pub name_in_progress: bool,
    /// Principal file name.
    ///
    /// §530
    pub job_name: i32,
    /// Has the transcript file been opened?
    ///
    /// §530
    pub log_opened: bool,
    /// The device-independent output goes here.
    ///
    /// §535
    pub dvi_file: PascalFile<u8>,
    /// Full name of the output file.
    ///
    /// §535
    pub output_file_name: i32,
    /// Full name of the log file.
    ///
    /// §535
    pub log_name: i32,
    /// §542
    pub tfm_file: PascalFile<u8>,
    /// The big collection of font data.
    ///
    /// §552
    pub font_info: Box<[MemoryWord]>,
    /// First unused word of `font_info`.
    ///
    /// §552
    pub fmem_ptr: i32,
    /// Largest internal font number in use.
    ///
    /// §552
    pub font_ptr: i32,
    /// Check sum.
    ///
    /// §552
    pub font_check: Box<[FourQuarters]>,
    /// “at” size.
    ///
    /// §552
    pub font_size: Box<[i32]>,
    /// “design” size.
    ///
    /// §552
    pub font_dsize: Box<[i32]>,
    /// How many font parameters are present.
    ///
    /// §552
    pub font_params: Box<[i32]>,
    /// Name of the font.
    ///
    /// §552
    pub font_name: Box<[i32]>,
    /// Area of the font.
    ///
    /// §552
    pub font_area: Box<[i32]>,
    /// Beginning (smallest) character code.
    ///
    /// §552
    pub font_bc: Box<[u8]>,
    /// Ending (largest) character code.
    ///
    /// §552
    pub font_ec: Box<[u8]>,
    /// Glue specification for interword space, `null` if not allocated.
    ///
    /// §552
    pub font_glue: Box<[i32]>,
    /// Has a character from this font actually appeared in the output?
    ///
    /// §552
    pub font_used: Box<[bool]>,
    /// Current `\hyphenchar` values.
    ///
    /// §552
    pub hyphen_char: Box<[i32]>,
    /// Current `\skewchar` values.
    ///
    /// §552
    pub skew_char: Box<[i32]>,
    /// Start of `lig_kern` program for left boundary character, `non_address` if there is none.
    ///
    /// §552
    pub bchar_label: Box<[i32]>,
    /// Boundary character, `non_char` if there is none.
    ///
    /// §552
    pub font_bchar: Box<[u16]>,
    /// `font_bchar` if it doesn’t exist in the font, otherwise `non_char`.
    ///
    /// §552
    pub font_false_bchar: Box<[u16]>,
    /// Base addresses for `char_info`.
    ///
    /// §553
    pub char_base: Box<[i32]>,
    /// Base addresses for widths.
    ///
    /// §553
    pub width_base: Box<[i32]>,
    /// Base addresses for heights.
    ///
    /// §553
    pub height_base: Box<[i32]>,
    /// Base addresses for depths.
    ///
    /// §553
    pub depth_base: Box<[i32]>,
    /// Base addresses for italic corrections.
    ///
    /// §553
    pub italic_base: Box<[i32]>,
    /// Base addresses for ligature/kerning programs.
    ///
    /// §553
    pub lig_kern_base: Box<[i32]>,
    /// Base addresses for kerns.
    ///
    /// §553
    pub kern_base: Box<[i32]>,
    /// Base addresses for extensible recipes.
    ///
    /// §553
    pub exten_base: Box<[i32]>,
    /// Base addresses for font parameters.
    ///
    /// §553
    pub param_base: Box<[i32]>,
    /// Nonexistent character information.
    ///
    /// §558
    pub null_character: FourQuarters,
    /// The number of pages that have been shipped out.
    ///
    /// §595
    pub total_pages: i32,
    /// Maximum height-plus-depth of pages shipped so far.
    ///
    /// §595
    pub max_v: i32,
    /// Maximum width of pages shipped so far.
    ///
    /// §595
    pub max_h: i32,
    /// Deepest nesting of `push` commands encountered so far.
    ///
    /// §595
    pub max_push: i32,
    /// Location of previous `bop` in the `DVI` output.
    ///
    /// §595
    pub last_bop: i32,
    /// Recent outputs that didn’t ship anything out.
    ///
    /// §595
    pub dead_cycles: i32,
    /// Are we inside a leader box?
    ///
    /// §595
    pub doing_leaders: bool,
    /// Character and font in current `char_node`.
    ///
    /// §595
    pub c: i32,
    /// Character and font in current `char_node`.
    ///
    /// §595
    pub f: i32,
    /// Size of current rule being output.
    ///
    /// §595
    pub rule_ht: i32,
    /// Size of current rule being output.
    ///
    /// §595
    pub rule_dp: i32,
    /// Size of current rule being output.
    ///
    /// §595
    pub rule_wd: i32,
    /// Current glue specification.
    ///
    /// §595
    pub g: i32,
    /// Quantities used in calculations for leaders.
    ///
    /// §595
    pub lq: i32,
    /// Quantities used in calculations for leaders.
    ///
    /// §595
    pub lr: i32,
    /// Buffer for `DVI` output.
    ///
    /// §598
    pub dvi_buf: Box<[u8]>,
    /// Half of `dvi_buf_size`.
    ///
    /// §598
    pub half_buf: i32,
    /// End of the current half buffer.
    ///
    /// §598
    pub dvi_limit: i32,
    /// The next available buffer address.
    ///
    /// §598
    pub dvi_ptr: i32,
    /// `dvi_buf_size` times the number of times the output buffer has been fully emptied.
    ///
    /// §598
    pub dvi_offset: i32,
    /// The number of bytes already output to `dvi_file`.
    ///
    /// §598
    pub dvi_gone: i32,
    /// Heads of the down and right stacks.
    ///
    /// §608
    pub down_ptr: i32,
    /// Heads of the down and right stacks.
    ///
    /// §608
    pub right_ptr: i32,
    /// A `DVI` reader program thinks we are here.
    ///
    /// §619
    pub dvi_h: i32,
    /// A `DVI` reader program thinks we are here.
    ///
    /// §619
    pub dvi_v: i32,
    /// TeX thinks we are here.
    ///
    /// §619
    pub cur_h: i32,
    /// TeX thinks we are here.
    ///
    /// §619
    pub cur_v: i32,
    /// The current font.
    ///
    /// §619
    pub dvi_f: i32,
    /// Current depth of output box nesting, initially `-1`.
    ///
    /// §619
    pub cur_s: i32,
    /// Glue found by `hpack` or `vpack`.
    ///
    /// §649
    pub total_stretch: Box<[i32]>,
    /// Glue found by `hpack` or `vpack`.
    ///
    /// §649
    pub total_shrink: Box<[i32]>,
    /// Badness of the most recently packaged box.
    ///
    /// §649
    pub last_badness: i32,
    /// Tail of adjustment list.
    ///
    /// §650
    pub adjust_tail: i32,
    /// Source file line where the current paragraph or alignment began; a negative value denotes alignment.
    ///
    /// §664
    pub pack_begin_line: i32,
    /// §687
    pub empty_field: TwoHalves,
    /// §687
    pub null_delimiter: FourQuarters,
    /// Beginning of mlist to be translated.
    ///
    /// §722
    pub cur_mlist: i32,
    /// Style code at current place in the list.
    ///
    /// §722
    pub cur_style: i32,
    /// Size code corresponding to `cur_style`.
    ///
    /// §722
    pub cur_size: i32,
    /// The math unit width corresponding to `cur_size`.
    ///
    /// §722
    pub cur_mu: i32,
    /// Should `mlist_to_hlist` insert penalties?
    ///
    /// §722
    pub mlist_penalties: bool,
    /// The `font` field of a `math_char`.
    ///
    /// §727
    pub cur_f: i32,
    /// The `character` field of a `math_char`.
    ///
    /// §727
    pub cur_c: i32,
    /// The `char_info` of a `math_char`, or a lig/kern instruction.
    ///
    /// §727
    pub cur_i: FourQuarters,
    /// Used to find inter-element spacing.
    ///
    /// §767
    pub magic_offset: i32,
    /// Current position in preamble list.
    ///
    /// §773
    pub cur_align: i32,
    /// Start of currently spanned columns in preamble list.
    ///
    /// §773
    pub cur_span: i32,
    /// Place to copy when extending a periodic preamble.
    ///
    /// §773
    pub cur_loop: i32,
    /// Most recently pushed-down alignment stack node.
    ///
    /// §773
    pub align_ptr: i32,
    /// Adjustment list pointers.
    ///
    /// §773
    pub cur_head: i32,
    /// Adjustment list pointers.
    ///
    /// §773
    pub cur_tail: i32,
    /// The `hlist_node` for the last line of the new paragraph.
    ///
    /// §817
    pub just_box: i32,
    /// Most recent node on passive list.
    ///
    /// §824
    pub passive: i32,
    /// Most recent node that has been printed.
    ///
    /// §824
    pub printed_node: i32,
    /// The number of passive nodes allocated on this pass.
    ///
    /// §824
    pub pass_number: i32,
    /// Distance from first active node to `cur_p`.
    ///
    /// §826
    pub active_width: Box<[i32]>,
    /// Distance from current active node.
    ///
    /// §826
    pub cur_active_width: Box<[i32]>,
    /// Length of an “empty” line.
    ///
    /// §826
    pub background: Box<[i32]>,
    /// Length being computed after current break.
    ///
    /// §826
    pub break_width: Box<[i32]>,
    /// Have we complained about infinite shrinkage?
    ///
    /// §828
    pub no_shrink_error_yet: bool,
    /// The current breakpoint under consideration.
    ///
    /// §831
    pub cur_p: i32,
    /// Is this our second attempt to break this paragraph?
    ///
    /// §831
    pub second_pass: bool,
    /// Is this our final attempt to break this paragraph?
    ///
    /// §831
    pub final_pass: bool,
    /// Maximum badness on feasible lines.
    ///
    /// §831
    pub threshold: i32,
    /// Best total demerits known for current line class and position, given the fitness.
    ///
    /// §836
    pub minimal_demerits: Box<[i32]>,
    /// Best total demerits known for current line class and position.
    ///
    /// §836
    pub minimum_demerits: i32,
    /// How to achieve `minimal_demerits`.
    ///
    /// §836
    pub best_place: Box<[i32]>,
    /// Corresponding line number.
    ///
    /// §836
    pub best_pl_line: Box<[i32]>,
    /// The length of discretionary material preceding a break.
    ///
    /// §842
    pub disc_width: i32,
    /// Line numbers `>easy_line` are equivalent in break nodes.
    ///
    /// §850
    pub easy_line: i32,
    /// Line numbers `>last_special_line` all have the same width.
    ///
    /// §850
    pub last_special_line: i32,
    /// The width of all lines `<=last_special_line`, if no `\parshape` has been specified.
    ///
    /// §850
    pub first_width: i32,
    /// The width of all lines `>last_special_line`.
    ///
    /// §850
    pub second_width: i32,
    /// Left margin to go with `first_width`.
    ///
    /// §850
    pub first_indent: i32,
    /// Left margin to go with `second_width`.
    ///
    /// §850
    pub second_indent: i32,
    /// Use this passive node and its predecessors.
    ///
    /// §875
    pub best_bet: i32,
    /// The demerits associated with `best_bet`.
    ///
    /// §875
    pub fewest_demerits: i32,
    /// Line number following the last line of the new paragraph.
    ///
    /// §875
    pub best_line: i32,
    /// The difference between `line_number(best_bet)` and the optimum `best_line`.
    ///
    /// §875
    pub actual_looseness: i32,
    /// The difference between the current line number and the optimum `best_line`.
    ///
    /// §875
    pub line_diff: i32,
    /// Word to be hyphenated.
    ///
    /// §895
    pub hc: Box<[u16]>,
    /// The number of positions occupied in `hc`; not always a `small_number`.
    ///
    /// §895
    pub hn: i32,
    /// Nodes `ha..hb` should be replaced by the hyphenated result.
    ///
    /// §895
    pub ha: i32,
    /// Nodes `ha..hb` should be replaced by the hyphenated result.
    ///
    /// §895
    pub hb: i32,
    /// Font number of the letters in `hc`.
    ///
    /// §895
    pub hf: i32,
    /// Like `hc`, before conversion to lowercase.
    ///
    /// §895
    pub hu: Box<[u16]>,
    /// Hyphen character of the relevant font.
    ///
    /// §895
    pub hyf_char: i32,
    /// Current hyphenation table of interest.
    ///
    /// §895
    pub cur_lang: i32,
    /// Current hyphenation table of interest.
    ///
    /// §895
    pub init_cur_lang: i32,
    /// Limits on fragment sizes.
    ///
    /// §895
    pub l_hyf: i32,
    /// Limits on fragment sizes.
    ///
    /// §895
    pub r_hyf: i32,
    /// Limits on fragment sizes.
    ///
    /// §895
    pub init_l_hyf: i32,
    /// Limits on fragment sizes.
    ///
    /// §895
    pub init_r_hyf: i32,
    /// Boundary character after `c_n`.
    ///
    /// §895
    pub hyf_bchar: i32,
    /// Odd values indicate discretionary hyphens.
    ///
    /// §903
    pub hyf: Box<[u8]>,
    /// List of punctuation characters preceding the word.
    ///
    /// §903
    pub init_list: i32,
    /// Does `init_list` represent a ligature?
    ///
    /// §903
    pub init_lig: bool,
    /// If so, did the ligature involve a left boundary?
    ///
    /// §903
    pub init_lft: bool,
    /// First hyphen in a ligature, if any.
    ///
    /// §908
    pub hyphen_passed: i32,
    /// Characters before and after the cursor.
    ///
    /// §910
    pub cur_l: i32,
    /// Characters before and after the cursor.
    ///
    /// §910
    pub cur_r: i32,
    /// Where a ligature should be detached.
    ///
    /// §910
    pub cur_q: i32,
    /// Unfinished business to the right of the cursor.
    ///
    /// §910
    pub lig_stack: i32,
    /// Should a ligature node be made for `cur_l`?
    ///
    /// §910
    pub ligature_present: bool,
    /// Did we hit a ligature with a boundary character?
    ///
    /// §910
    pub lft_hit: bool,
    /// Did we hit a ligature with a boundary character?
    ///
    /// §910
    pub rt_hit: bool,
    /// `trie_link`, `trie_char`, `trie_op`.
    ///
    /// §924
    pub trie: Box<[TwoHalves]>,
    /// Position `k-j` of `n_j`.
    ///
    /// §924
    pub hyf_distance: Box<[u8]>,
    /// Value of `n_j`.
    ///
    /// §924
    pub hyf_num: Box<[u8]>,
    /// Continuation code.
    ///
    /// §924
    pub hyf_next: Box<[u16]>,
    /// Offset for current language.
    ///
    /// §924
    pub op_start: Box<[u16]>,
    /// Exception words.
    ///
    /// §929
    pub hyph_word: Box<[i32]>,
    /// Lists of hyphen positions.
    ///
    /// §929
    pub hyph_list: Box<[i32]>,
    /// The number of words in the exception dictionary.
    ///
    /// §929
    pub hyph_count: i32,
    /// Trie op codes for quadruples.
    ///
    /// §946
    pub trie_op_hash: Box<[u16]>,
    /// Largest opcode used so far for this language.
    ///
    /// §946
    pub trie_used: Box<[u16]>,
    /// Language part of a hashed quadruple.
    ///
    /// §946
    pub trie_op_lang: Box<[u8]>,
    /// Opcode corresponding to a hashed quadruple.
    ///
    /// §946
    pub trie_op_val: Box<[u16]>,
    /// Number of stored ops so far.
    ///
    /// §946
    pub trie_op_ptr: i32,
    /// Characters to match.
    ///
    /// §950
    pub trie_c: Box<[u8]>,
    /// Operations to perform.
    ///
    /// §950
    pub trie_o: Box<[u16]>,
    /// Left subtrie links.
    ///
    /// §950
    pub trie_l: Box<[i32]>,
    /// Right subtrie links.
    ///
    /// §950
    pub trie_r: Box<[i32]>,
    /// The number of nodes in the trie.
    ///
    /// §950
    pub trie_ptr: i32,
    /// Used to identify equivalent subtries.
    ///
    /// §950
    pub trie_hash: Box<[i32]>,
    /// Does a family start here?
    ///
    /// §953
    pub trie_taken: Box<[bool]>,
    /// The first possible slot for each character.
    ///
    /// §953
    pub trie_min: Box<[i32]>,
    /// Largest location used in `trie`.
    ///
    /// §953
    pub trie_max: i32,
    /// Is the trie still in linked form?
    ///
    /// §953
    pub trie_not_ready: bool,
    /// Height of the best box, without stretching or shrinking.
    ///
    /// §974
    pub best_height_plus_depth: i32,
    /// The final node on the current page.
    ///
    /// §983
    pub page_tail: i32,
    /// What is on the current page so far?
    ///
    /// §983
    pub page_contents: i32,
    /// Maximum box depth on page being built.
    ///
    /// §983
    pub page_max_depth: i32,
    /// Break here to get the best page known so far.
    ///
    /// §983
    pub best_page_break: i32,
    /// The score for this currently best page.
    ///
    /// §983
    pub least_page_cost: i32,
    /// Its `page_goal`.
    ///
    /// §983
    pub best_size: i32,
    /// Height and glue of the current page.
    ///
    /// §985
    pub page_so_far: Box<[i32]>,
    /// Used to implement `\lastskip`.
    ///
    /// §985
    pub last_glue: i32,
    /// Used to implement `\lastpenalty`.
    ///
    /// §985
    pub last_penalty: i32,
    /// Used to implement `\lastkern`.
    ///
    /// §985
    pub last_kern: i32,
    /// Sum of the penalties for insertions that were held over.
    ///
    /// §985
    pub insert_penalties: i32,
    /// Are we in the midst of an output routine?
    ///
    /// §992
    pub output_active: bool,
    /// The current font.
    ///
    /// §1035
    pub main_f: i32,
    /// Character information bytes for `cur_l`.
    ///
    /// §1035
    pub main_i: FourQuarters,
    /// Ligature/kern command.
    ///
    /// §1035
    pub main_j: FourQuarters,
    /// Index into `font_info`.
    ///
    /// §1035
    pub main_k: i32,
    /// Temporary register for list manipulation.
    ///
    /// §1035
    pub main_p: i32,
    /// Space factor value.
    ///
    /// §1035
    pub main_s: i32,
    /// Boundary character of current font, or `non_char`.
    ///
    /// §1035
    pub bchar: i32,
    /// Nonexistent character matching `bchar`, or `non_char`.
    ///
    /// §1035
    pub false_bchar: i32,
    /// Should the left boundary be ignored?
    ///
    /// §1035
    pub cancel_boundary: bool,
    /// Should we insert a discretionary node?
    ///
    /// §1035
    pub ins_disc: bool,
    /// Box to be placed into its context.
    ///
    /// §1077
    pub cur_box: i32,
    /// Zero, or a saved token.
    ///
    /// §1269
    pub after_token: i32,
    /// Has the long `\errmessage` help been used?
    ///
    /// §1284
    pub long_help_seen: bool,
    /// §1302
    pub format_ident: i32,
    /// For input or output of format information.
    ///
    /// §1308
    pub fmt_file: PascalFile<MemoryWord>,
    /// A sacrifice of purity for economy.
    ///
    /// §1334
    pub ready_already: i32,
    /// §1345
    pub write_file: Box<[TextFile]>,
    /// §1345
    pub write_open: Box<[bool]>,
    /// `eqtb` address of `\write`.
    ///
    /// §1348
    pub write_loc: i32,
    pub external: ExternalState,
}
impl Tex {
    pub fn new() -> Self {
        Tex {
            output: stdout(),
            bad: 0,
            name_is_local: false,
            xord: boxed(256),
            xchr: boxed(256),
            name_of_file: boxed(4096),
            name_length: 0,
            buffer: boxed(200001),
            first: 0,
            last: 0,
            max_buf_stack: 0,
            term_in: zero(),
            term_out: zero(),
            str_pool: boxed(6250001),
            str_start: boxed(500001),
            pool_ptr: 0,
            str_ptr: 0,
            init_pool_ptr: 0,
            init_str_ptr: 0,
            pool_file: zero(),
            log_file: zero(),
            selector: 0,
            dig: boxed(23),
            tally: 0,
            term_offset: 0,
            file_offset: 0,
            trick_buf: boxed(80),
            trick_count: 0,
            first_count: 0,
            interaction: 0,
            deletions_allowed: false,
            set_box_allowed: false,
            history: 0,
            error_count: 0,
            help_line: boxed(6),
            help_ptr: 0,
            use_err_help: false,
            interrupt: 0,
            ok_to_interrupt: false,
            arith_error: false,
            remainder: 0,
            temp_ptr: 0,
            mem: boxed(5000000),
            lo_mem_max: 0,
            hi_mem_min: 0,
            var_used: 0,
            dyn_used: 0,
            avail: 0,
            mem_end: 0,
            rover: 0,
            font_in_short_display: 0,
            depth_threshold: 0,
            breadth_max: 0,
            nest: boxed(1001),
            nest_ptr: 0,
            max_nest_stack: 0,
            cur_list: zero(),
            shown_mode: 0,
            old_setting: 0,
            sys_time: 0,
            sys_day: 0,
            sys_month: 0,
            sys_year: 0,
            eqtb: boxed(627750),
            xeq_level: boxed(844),
            hash: boxed(624011),
            hash_used: 0,
            no_new_control_sequence: false,
            cs_count: 0,
            save_stack: boxed(200001),
            save_ptr: 0,
            max_save_stack: 0,
            cur_level: 0,
            cur_group: 0,
            cur_boundary: 0,
            mag_set: 0,
            cur_cmd: 0,
            cur_chr: 0,
            cur_cs: 0,
            cur_tok: 0,
            input_stack: boxed(10001),
            input_ptr: 0,
            max_in_stack: 0,
            cur_input: zero(),
            in_open: 0,
            open_parens: 0,
            input_file: boxed(15),
            line: 0,
            line_stack: boxed(15),
            scanner_status: 0,
            warning_index: 0,
            def_ref: 0,
            param_stack: boxed(20001),
            param_ptr: 0,
            max_param_stack: 0,
            align_state: 0,
            base_ptr: 0,
            par_loc: 0,
            par_token: 0,
            force_eof: false,
            cur_mark: boxed(5),
            long_state: 0,
            pstack: boxed(9),
            cur_val: 0,
            cur_val_level: 0,
            radix: 0,
            cur_order: 0,
            read_file: boxed(16),
            read_open: boxed(17),
            cond_ptr: 0,
            if_limit: 0,
            cur_if: 0,
            if_line: 0,
            skip_line: 0,
            cur_name: 0,
            cur_area: 0,
            cur_ext: 0,
            area_delimiter: 0,
            ext_delimiter: 0,
            quoted_filename: false,
            stop_at_space: false,
            tex_format_default: boxed(9),
            name_in_progress: false,
            job_name: 0,
            log_opened: false,
            dvi_file: zero(),
            output_file_name: 0,
            log_name: 0,
            tfm_file: zero(),
            font_info: boxed(8000001),
            fmem_ptr: 0,
            font_ptr: 0,
            font_check: boxed(9001),
            font_size: boxed(9001),
            font_dsize: boxed(9001),
            font_params: boxed(9001),
            font_name: boxed(9001),
            font_area: boxed(9001),
            font_bc: boxed(9001),
            font_ec: boxed(9001),
            font_glue: boxed(9001),
            font_used: boxed(9001),
            hyphen_char: boxed(9001),
            skew_char: boxed(9001),
            bchar_label: boxed(9001),
            font_bchar: boxed(9001),
            font_false_bchar: boxed(9001),
            char_base: boxed(9001),
            width_base: boxed(9001),
            height_base: boxed(9001),
            depth_base: boxed(9001),
            italic_base: boxed(9001),
            lig_kern_base: boxed(9001),
            kern_base: boxed(9001),
            exten_base: boxed(9001),
            param_base: boxed(9001),
            null_character: zero(),
            total_pages: 0,
            max_v: 0,
            max_h: 0,
            max_push: 0,
            last_bop: 0,
            dead_cycles: 0,
            doing_leaders: false,
            c: 0,
            f: 0,
            rule_ht: 0,
            rule_dp: 0,
            rule_wd: 0,
            g: 0,
            lq: 0,
            lr: 0,
            dvi_buf: boxed(16385),
            half_buf: 0,
            dvi_limit: 0,
            dvi_ptr: 0,
            dvi_offset: 0,
            dvi_gone: 0,
            down_ptr: 0,
            right_ptr: 0,
            dvi_h: 0,
            dvi_v: 0,
            cur_h: 0,
            cur_v: 0,
            dvi_f: 0,
            cur_s: 0,
            total_stretch: boxed(4),
            total_shrink: boxed(4),
            last_badness: 0,
            adjust_tail: 0,
            pack_begin_line: 0,
            empty_field: zero(),
            null_delimiter: zero(),
            cur_mlist: 0,
            cur_style: 0,
            cur_size: 0,
            cur_mu: 0,
            mlist_penalties: false,
            cur_f: 0,
            cur_c: 0,
            cur_i: zero(),
            magic_offset: 0,
            cur_align: 0,
            cur_span: 0,
            cur_loop: 0,
            align_ptr: 0,
            cur_head: 0,
            cur_tail: 0,
            just_box: 0,
            passive: 0,
            printed_node: 0,
            pass_number: 0,
            active_width: boxed(6),
            cur_active_width: boxed(6),
            background: boxed(6),
            break_width: boxed(6),
            no_shrink_error_yet: false,
            cur_p: 0,
            second_pass: false,
            final_pass: false,
            threshold: 0,
            minimal_demerits: boxed(4),
            minimum_demerits: 0,
            best_place: boxed(4),
            best_pl_line: boxed(4),
            disc_width: 0,
            easy_line: 0,
            last_special_line: 0,
            first_width: 0,
            second_width: 0,
            first_indent: 0,
            second_indent: 0,
            best_bet: 0,
            fewest_demerits: 0,
            best_line: 0,
            actual_looseness: 0,
            line_diff: 0,
            hc: boxed(66),
            hn: 0,
            ha: 0,
            hb: 0,
            hf: 0,
            hu: boxed(64),
            hyf_char: 0,
            cur_lang: 0,
            init_cur_lang: 0,
            l_hyf: 0,
            r_hyf: 0,
            init_l_hyf: 0,
            init_r_hyf: 0,
            hyf_bchar: 0,
            hyf: boxed(65),
            init_list: 0,
            init_lig: false,
            init_lft: false,
            hyphen_passed: 0,
            cur_l: 0,
            cur_r: 0,
            cur_q: 0,
            lig_stack: 0,
            ligature_present: false,
            lft_hit: false,
            rt_hit: false,
            trie: boxed(1100001),
            hyf_distance: boxed(35111),
            hyf_num: boxed(35111),
            hyf_next: boxed(35111),
            op_start: boxed(256),
            hyph_word: boxed(8192),
            hyph_list: boxed(8192),
            hyph_count: 0,
            trie_op_hash: boxed(70223),
            trie_used: boxed(256),
            trie_op_lang: boxed(35111),
            trie_op_val: boxed(35111),
            trie_op_ptr: 0,
            trie_c: boxed(1100001),
            trie_o: boxed(1100001),
            trie_l: boxed(1100001),
            trie_r: boxed(1100001),
            trie_ptr: 0,
            trie_hash: boxed(1100001),
            trie_taken: boxed(1100000),
            trie_min: boxed(256),
            trie_max: 0,
            trie_not_ready: false,
            best_height_plus_depth: 0,
            page_tail: 0,
            page_contents: 0,
            page_max_depth: 0,
            best_page_break: 0,
            least_page_cost: 0,
            best_size: 0,
            page_so_far: boxed(8),
            last_glue: 0,
            last_penalty: 0,
            last_kern: 0,
            insert_penalties: 0,
            output_active: false,
            main_f: 0,
            main_i: zero(),
            main_j: zero(),
            main_k: 0,
            main_p: 0,
            main_s: 0,
            bchar: 0,
            false_bchar: 0,
            cancel_boundary: false,
            ins_disc: false,
            cur_box: 0,
            after_token: 0,
            long_help_seen: false,
            format_ident: 0,
            fmt_file: zero(),
            ready_already: 0,
            write_file: boxed(16),
            write_open: boxed(18),
            write_loc: 0,
            external: ExternalState::default(),
        }
    }
    pub fn entry(label: i32) -> usize {
        match label {
            1 => 1,
            9998 => 2,
            9999 => 3,
            _ => 0,
        }
    }
}
pub mod part_01_introduction;
pub mod part_02_the_character_set;
pub mod part_03_input_and_output;
pub mod part_04_string_handling;
pub mod part_05_on_line_and_off_line_printing;
pub mod part_06_reporting_errors;
pub mod part_07_arithmetic_with_scaled_dimensions;
pub mod part_08_packed_data;
pub mod part_09_dynamic_memory_allocation;
pub mod part_10_data_structures_for_boxes_and_their_friends;
pub mod part_11_memory_layout;
pub mod part_12_displaying_boxes;
pub mod part_13_destroying_boxes;
pub mod part_14_copying_boxes;
pub mod part_15_the_command_codes;
pub mod part_16_the_semantic_nest;
pub mod part_17_the_table_of_equivalents;
pub mod part_18_the_hash_table;
pub mod part_19_saving_and_restoring_equivalents;
pub mod part_20_token_lists;
pub mod part_21_introduction_to_the_syntactic_routines;
pub mod part_22_input_stacks_and_states;
pub mod part_23_maintaining_the_input_stacks;
pub mod part_24_getting_the_next_token;
pub mod part_25_expanding_the_next_token;
pub mod part_26_basic_scanning_subroutines;
pub mod part_27_building_token_lists;
pub mod part_28_conditional_processing;
pub mod part_29_file_names;
pub mod part_30_font_metric_data;
pub mod part_31_device_independent_file_format;
pub mod part_32_shipping_pages_out;
pub mod part_33_packaging;
pub mod part_34_data_structures_for_math_mode;
pub mod part_35_subroutines_for_math_mode;
pub mod part_36_typesetting_math_formulas;
pub mod part_37_alignment;
pub mod part_38_breaking_paragraphs_into_lines;
pub mod part_39_breaking_paragraphs_into_lines_continued;
pub mod part_40_pre_hyphenation;
pub mod part_41_post_hyphenation;
pub mod part_42_hyphenation;
pub mod part_43_initializing_the_hyphenation_tables;
pub mod part_44_breaking_vertical_lists_into_pages;
pub mod part_45_the_page_builder;
pub mod part_46_the_chief_executive;
pub mod part_47_building_boxes_and_lists;
pub mod part_48_building_math_lists;
pub mod part_49_mode_independent_processing;
pub mod part_50_dumping_and_undumping_the_tables;
pub mod part_51_the_main_program;
pub mod part_52_debugging;
pub mod part_53_extensions;
pub mod part_54_system_dependent_changes;
pub mod part_55_index;
include!("clock.rs");
include!("search.rs");
include!("tex_externals.rs");

/// `tex [FIRST LINE]`
///
/// TeX reads its first line from the arguments, or from the terminal when there
/// are none. It looks for files in the directories of `TEXINPUTS`, `TEXFONTS`
/// and `TEXFORMATS`.
fn main() {
    let mut tex = Tex::new();
    tex.pool_file.bind_bytes(POOL);
    let line = std::env::args().skip(1).collect::<Vec<_>>().join(" ");
    if !line.is_empty() {
        tex.term_in.bind_bytes((line + "\n").into_bytes());
    }
    run(&mut tex, Tex::main_program, Tex::entry);
    if tex.term_offset > 0 {
        println!();
    }
    // Leaving this way runs no destructors, and the files are closed by theirs.
    let failed = tex.history > WARNING_ISSUED;
    drop(tex);
    std::process::exit(failed.into());
}
