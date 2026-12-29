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
pub use part_18_the_hash_table::*;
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
pub use part_32a_pdftex_basic::*;
pub use part_32b_pdftex_output_low_level_subroutines::*;
pub use part_32d_the_cross_reference_table::*;
pub use part_32e_font_processing::*;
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
pub use part_53a_the_extended_features_of_e_tex::*;
pub const POOL: &[u8] = b"02.6\n0229\n11buffer size\n09pool size\n17number of strings\n03???\n13m2d5c2l5x2v5i\n28End of file on the terminal!\n02! \n42(That makes 100 errors; please try again.)\n02? \n22You want to edit file \n09 at line \n60Type <return> to proceed, S to scroll future error messages,\n44R to run without stopping, Q to run quietly,\n23I to insert something, \n20E to edit your file,\n561 or ... or 9 to ignore the next 1 to 9 tokens of input,\n22H for help, X to quit.\n13OK, entering \n09batchmode\n11nonstopmode\n10scrollmode\n03...\n07insert>\n44I have just deleted some text, as you asked.\n48You can now delete more, or insert, or whatever.\n50Sorry, I don't know how to help in this situation.\n36Maybe you should try asking a human?\n42Sorry, I already gave what help I could...\n59An error might have occurred before I noticed any problems.\n45``If all else fails, read the instructions.''\n02 (\n14Emergency stop\n30TeX capacity exceeded, sorry [\n44If you really absolutely need more capacity,\n35you can ask a wizard to enlarge me.\n19This can't happen (\n59I'm broken. Please show this to someone who can fix can fix\n35I can't go on meeting you like this\n55One of your faux pas seems to have wounded me deeply...\n59in fact, I'm barely conscious. Please fix it and try again.\n12Interruption\n09You rang?\n58Try to insert an instruction for me (e.g., `I\\showlists'),\n43unless you just want to quit by typing `X'.\n13Logarithm of \n23 has been replaced by 0\n48Since I don't take logs of non-positive numbers,\n52I'm zeroing this one. Proceed, with fingers crossed.\n16main memory size\n24AVAIL list clobbered at \n31Double-AVAIL list clobbered at \n24Doubly free location at \n12Bad flag at \n14New busy locs:\n05LINK(\n05INFO(\n02pt\n02[]\n10CLOBBERED.\n04foul\n03fil\n06 plus \n07 minus \n03 []\n26Bad link, display aborted.\n04etc.\n04kern\n14 (left margin)\n15 (right margin)\n18Unknown node type!\n05unset\n04box(\n02)x\n10, shifted \n09 columns)\n10, stretch \n09, shrink \n11, glue set \n02- \n03< -\n05rule(\n06insert\n15, natural size \n08; split(\n14); float cost \n04glue\n09nonscript\n05mskip\n02mu\n00\n08leaders \n13 (for accent)\n37 (for \\pdfprependkern/\\pdfappendkern)\n05mkern\n03end\n05begin\n04math\n02on\n03off\n13, surrounded \n11 (ligature \n08penalty \n13discretionary\n11 replacing \n04mark\n07vadjust\n05 pre \n08flushing\n07copying\n08vertical\n10horizontal\n12display math\n02no\n17internal vertical\n21restricted horizontal\n05 mode\n18semantic nest size\n04### \n17 entered at line \n10 (language\n10:hyphenmin\n18 (\\output routine)\n25### recent contributions:\n10prevdepth \n07ignored\n11, prevgraf \n05 line\n12spacefactor \n19, current language \n31this will begin denominator of:\n08lineskip\n12baselineskip\n07parskip\n16abovedisplayskip\n16belowdisplayskip\n21abovedisplayshortskip\n21belowdisplayshortskip\n08leftskip\n09rightskip\n07topskip\n12splittopskip\n07tabskip\n09spaceskip\n10xspaceskip\n11parfillskip\n10thinmuskip\n09medmuskip\n11thickmuskip\n25[unknown glue parameter!]\n04skip\n06muskip\n06output\n08everypar\n09everymath\n12everydisplay\n09everyhbox\n09everyvbox\n08everyjob\n07everycr\n07errhelp\n12pdfpagesattr\n11pdfpageattr\n16pdfpageresources\n09pdfpkmode\n04toks\n04ETC.\n03box\n04void\n12current font\n08textfont\n10scriptfont\n16scriptscriptfont\n07catcode\n06lccode\n06uccode\n06sfcode\n08mathcode\n12pretolerance\n09tolerance\n11linepenalty\n13hyphenpenalty\n15exhyphenpenalty\n11clubpenalty\n12widowpenalty\n19displaywidowpenalty\n13brokenpenalty\n12binoppenalty\n10relpenalty\n17predisplaypenalty\n18postdisplaypenalty\n16interlinepenalty\n20doublehyphendemerits\n19finalhyphendemerits\n11adjdemerits\n03mag\n15delimiterfactor\n09looseness\n04time\n03day\n05month\n04year\n14showboxbreadth\n12showboxdepth\n08hbadness\n08vbadness\n07pausing\n13tracingonline\n13tracingmacros\n12tracingstats\n17tracingparagraphs\n12tracingpages\n13tracingoutput\n16tracinglostchars\n15tracingcommands\n15tracingrestores\n06uchyph\n13outputpenalty\n13maxdeadcycles\n09hangafter\n15floatingpenalty\n10globaldefs\n03fam\n10escapechar\n17defaulthyphenchar\n15defaultskewchar\n11endlinechar\n11newlinechar\n08language\n13lefthyphenmin\n14righthyphenmin\n14holdinginserts\n17errorcontextlines\n09pdfoutput\n16pdfcompresslevel\n19pdfobjcompresslevel\n16pdfdecimaldigits\n12pdfmovechars\n18pdfimageresolution\n15pdfpkresolution\n16pdfuniqueresname\n28pdfoptionalwaysusepdfpagebox\n31pdfoptionpdfinclusionerrorlevel\n15pdfmajorversion\n15pdfminorversion\n15pdfforcepagebox\n10pdfpagebox\n22pdfinclusionerrorlevel\n08pdfgamma\n13pdfimagegamma\n15pdfimagehicolor\n18pdfimageapplygamma\n16pdfadjustspacing\n16pdfprotrudechars\n15pdftracingfonts\n22pdfadjustinterwordglue\n14pdfprependkern\n13pdfappendkern\n15pdfgentounicode\n12pdfdraftmode\n21pdfinclusioncopyfonts\n25pdfsuppresswarningdupdest\n24pdfsuppresswarningdupmap\n27pdfsuppresswarningpagegroup\n15pdfinfoomitdate\n19pdfsuppressptexinfo\n14pdfomitcharset\n15pdfomitinfodict\n14pdfomitprocset\n20pdfptexuseunderscore\n28[unknown integer parameter!]\n24pdfoptionpdfminorversion\n05count\n07delcode\n09parindent\n12mathsurround\n13lineskiplimit\n05hsize\n05vsize\n08maxdepth\n13splitmaxdepth\n11boxmaxdepth\n05hfuzz\n05vfuzz\n18delimitershortfall\n18nulldelimiterspace\n11scriptspace\n14predisplaysize\n12displaywidth\n13displayindent\n12overfullrule\n10hangindent\n07hoffset\n07voffset\n16emergencystretch\n10pdfhorigin\n10pdfvorigin\n12pdfpagewidth\n13pdfpageheight\n13pdflinkmargin\n13pdfdestmargin\n15pdfthreadmargin\n18pdffirstlineheight\n16pdflastlinedepth\n17pdfeachlineheight\n16pdfeachlinedepth\n15pdfignoreddimen\n10pdfpxdimen\n26[unknown dimen parameter!]\n05dimen\n06EQUIV(\n12notexpanded:\n12pdfprimitive\n09hash size\n14primitive size\n06csname\n09endcsname\n11IMPOSSIBLE.\n12NONEXISTENT.\n06accent\n07advance\n15afterassignment\n10aftergroup\n10begingroup\n04char\n09delimiter\n06divide\n08endgroup\n11expandafter\n04font\n15letterspacefont\n11pdfcopyfont\n09fontdimen\n06halign\n05hrule\n12ignorespaces\n10mathaccent\n08mathchar\n10mathchoice\n08multiply\n07noalign\n10noboundary\n08noexpand\n04omit\n08parshape\n07penalty\n08prevgraf\n07radical\n04read\n05relax\n06setbox\n03the\n06valign\n07vcenter\n05vrule\n09save size\n15grouping levels\n11reassigning\n08changing\n04into\n17globally changing\n08curlevel\n09retaining\n09restoring\n05SAVE(\n28Incompatible magnification (\n02);\n36 the previous value will be retained\n58I can handle only one magnification ratio per job. So I've\n59reverted to the magnification you used earlier on this run.\n46Illegal magnification has been changed to 1000\n52The magnification ratio must be between 1 and 32768.\n04BAD.\n02->\n22begin-group character \n20end-group character \n21math shift character \n26macro parameter character \n22superscript character \n20subscript character \n25end of alignment template\n12blank space \n11the letter \n14the character \n23[unknown command code!]\n02: \n07(level \n08Runaway \n10definition\n08argument\n08preamble\n04text\n03<*>\n09<insert> \n06<read \n02l.\n11<argument> \n11<template> \n16<recently read> \n19<to be read again> \n16<inserted text> \n09<output> \n11<everypar> \n12<everymath> \n15<everydisplay> \n12<everyhbox> \n12<everyvbox> \n11<everyjob> \n10<everycr> \n07<mark> \n11<everyeof> \n08<write> \n16input stack size\n05write\n48(interwoven alignment preambles are not allowed)\n17text input levels\n03par\n11Incomplete \n34; all text was ignored after line \n54A forbidden control sequence occurred in skipped text.\n59This kind of error happens when you say `\\if...' and forget\n59the matching `\\fi'. I've inserted a `\\fi'; this might work.\n53The file ended while I was skipping conditional text.\n10File ended\n32Forbidden control sequence found\n16 while scanning \n04 of \n46I suspect you have forgotten a `}', causing me\n41to read past where you wanted me to stop.\n49I'll try to recover; but if the error is serious,\n51you'd better type `E' or `X' now and fix your file.\n03use\n39Text line contains an invalid character\n53A funny symbol that I can't read has just been input.\n48Continue, and I'll forget that it ever happened.\n37(Please type a command or say `\\end')\n38*** (job aborted, no legal \\end found)\n02=>\n26Undefined control sequence\n47The control sequence at the end of the top line\n52of your error message was never \\def'ed. If you have\n55misspelled it (e.g., `\\hobx'), type `I' and the correct\n51spelling (e.g., `I\\hbox'). Otherwise just continue,\n45and I'll forget about whatever was undefined.\n08Missing \n09 inserted\n53The control sequence marked <to be read again> should\n42not appear between \\csname and \\endcsname.\n05input\n08endinput\n07topmark\n09firstmark\n07botmark\n14splitfirstmark\n12splitbotmark\n20parameter stack size\n12Argument of \n15 has an extra }\n58I've run across a `}' that doesn't seem to match anything.\n52For example, `\\def\\a#1{...}' and `\\a}' would produce\n54this error. If you simply proceed now, the `\\par' that\n52I've just inserted will cause me to report a runaway\n54argument that might be the root of the problem. But if\n57your `}' was spurious, just type `2' and it will go away.\n23Paragraph ended before \n13 was complete\n58I suspect you've forgotten a `}', causing me to apply this\n54control sequence to too much text. How can we recover?\n59My plan is to forget the whole thing and hope for the best.\n07Use of \n29 doesn't match its definition\n54If you say, e.g., `\\def\\a1{...}', then you must always\n52put `1' after `\\a', since control sequence names are\n52made up of letters only. The macro here has not been\n51followed by the required stuff, so I'm ignoring it.\n02<-\n18Missing { inserted\n52A left brace was mandatory here, so I've put one in.\n55You might want to delete and/or insert some corrections\n48so that I will find a matching right brace soon.\n54(If you're confused by all this, try typing `I}' now.)\n23Incompatible glue units\n52I'm going to assume that 1mu=1pt when they're mixed.\n31Missing number, treated as zero\n47A number should have been here; I inserted `0'.\n54(If you can't figure out why I needed to see a number,\n51look up `weird error' in the index to The TeXbook.)\n11spacefactor\n09prevdepth\n10deadcycles\n15insertpenalties\n02wd\n02ht\n02dp\n11lastpenalty\n08lastkern\n08lastskip\n11inputlineno\n07badness\n13pdftexversion\n10pdflastobj\n12pdflastxform\n13pdflastximage\n18pdflastximagepages\n12pdflastannot\n11pdflastxpos\n11pdflastypos\n09pdfretval\n23pdflastximagecolordepth\n14pdfelapsedtime\n14pdfshellescape\n13pdfrandomseed\n11pdflastlink\n09Improper \n54You can refer to \\spacefactor only in horizontal mode;\n54you can refer to \\prevdepth only in vertical mode; and\n48neither of these is meaningful inside \\write. So\n52I'm forgetting what you said and using zero instead.\n15You can't use `\n08' after \n17Bad register code\n44A register number must be between 0 and 255.\n27I changed this one to zero.\n18Bad character code\n45A character number must be between 0 and 255.\n10Bad number\n51Since I expected to read a number between 0 and 15,\n12Bad mathchar\n46A mathchar number must be between 0 and 32767.\n18Bad delimiter code\n56A numeric delimiter code must be between 0 and 2^{27}-1.\n28Improper alphabetic constant\n56A one-character control sequence belongs after a ` mark.\n37So I'm essentially inserting \\0 here.\n14Number too big\n54I can only go up to 2147483647='17777777777=\"7FFFFFFF,\n42so I'm using that number instead of yours.\n04true\n25Illegal unit of measure (\n18replaced by filll)\n35I dddon't go any higher than filll.\n02em\n02ex\n02px\n12mu inserted)\n48The unit of measurement in math glue must be mu.\n51To recover gracefully from this error, it's best to\n52delete the erroneous units; e.g., type `2' to delete\n45two letters. (See Chapter 27 of The TeXbook.)\n02in\n02pc\n02cm\n02mm\n02bp\n02dd\n02cc\n02nd\n02nc\n02sp\n12pt inserted)\n49Dimensions can be in units of em, ex, in, pt, pc,\n58cm, mm, dd, cc, nd, nc, bp, or sp; but yours is a new one!\n59I'll assume that you meant to say pt, for printer's points.\n19Dimension too large\n50I can't work with sizes bigger than about 19 feet.\n46Continue and I'll use the largest value I can.\n04plus\n05minus\n05width\n06height\n05depth\n06number\n12romannumeral\n06string\n07meaning\n08fontname\n08expanded\n14pdftexrevision\n12pdftexbanner\n11pdffontname\n13pdffontobjnum\n11pdffontsize\n10pdfpageref\n14leftmarginkern\n15rightmarginkern\n12pdfxformname\n15pdfescapestring\n13pdfescapename\n12pdfescapehex\n14pdfunescapehex\n15pdfcreationdate\n14pdffilemoddate\n11pdffilesize\n12pdfmdfivesum\n11pdffiledump\n08pdfmatch\n12pdflastmatch\n09pdfstrcmp\n17pdfcolorstackinit\n17pdfuniformdeviate\n16pdfnormaldeviate\n07jobname\n11pdfinsertht\n13pdfximagebbox\n12eTeXrevision\n23invalid font identifier\n07pageref\n19invalid page number\n10marginkern\n25a non-empty hbox expected\n04file\n06offset\n15Bad file offset\n45A file offset must be between 0 and 2^{31}-1,\n06length\n15Bad dump length\n45A dump length must be between 0 and 2^{31}-1,\n05icase\n08subcount\n16Bad match number\n43Since I expected zero or a positive number,\n04page\n06direct\n21Too many color stacks\n47The number of color stacks is limited to 32768.\n40I'll use the default color stack 0 here.\n17invalid parameter\n04 at \n60Where was the left brace? You said something like `\\def\\a}',\n43which I'm going to interpret as `\\def\\a{}'.\n32You already have nine parameters\n45I'm going to ignore the # sign you just used,\n38as well as the token that followed it.\n41Parameters must be numbered consecutively\n57I've inserted the digit you should have used after the #.\n36Type `1' to delete what you did use.\n42Illegal parameter number in definition of \n41You meant to type ## instead of #, right?\n56Or maybe a } was forgotten somewhere earlier, and things\n58are all screwed up? I'm going to assume that you meant ##.\n49*** (cannot \\read from terminal in nonstop modes)\n18File ended within \n33This \\read has unbalanced braces.\n02if\n05ifcat\n05ifnum\n05ifdim\n05ifodd\n07ifvmode\n07ifhmode\n07ifmmode\n07ifinner\n06ifvoid\n06ifhbox\n06ifvbox\n03ifx\n05ifeof\n06iftrue\n07iffalse\n06ifcase\n14ifpdfprimitive\n06unless\n02fi\n02or\n04else\n06Extra \n44I'm ignoring this; it doesn't match any \\if.\n06{true}\n07{false}\n23Missing = inserted for \n48I was expecting to see `<', `=', or `>'. Didn't.\n06{case \n10TeXinputs:\n09TeXfonts:\n04.fmt\n15input file name\n19I can't find file `\n23I can't write on file `\n02'.\n04.tex\n43(Press Enter to retry, or Control-D to exit\n29; default file extension is `\n20Please type another \n45*** (job aborted, file error in nonstop mode)\n04.dvi\n20file name for output\n06texput\n04.log\n02**\n20transcript file name\n02  \n02./\n08nullfont\n05Font \n08 scaled \n36 not loadable: Bad metric (TFM) file\n42 not loadable: Metric (TFM) file not found\n50I wasn't able to read the size data for this font,\n40so I will ignore the font specification.\n48[Wizards can fix TFM files using TFtoPL/PLtoTF.]\n46You might try inserting a different font spec;\n57e.g., type `I\\font<same font id>=<substitute font name>'.\n04.tfm\n33 not loaded: Not enough room left\n52I'm afraid I won't be able to make use of this font,\n55because my memory for character-size data is too small.\n51If you're really stuck, ask a wizard to enlarge me.\n58Or maybe try `I\\font<same font id>=<name of loaded font>'.\n17size is too large\n14store_scaled_f\n10vf scaling\n23Missing font identifier\n42I was looking for a control sequence whose\n42current meaning has been defined by \\font.\n10 has only \n21 fontdimen parameters\n51To increase the number of font parameters, you must\n53use \\fontdimen immediately after the \\font is loaded.\n11font memory\n31Missing character: There is no \n09 in font \n12 TeX output \n08vlistout\n31Completed box being shipped out\n21Memory usage before: \n08 after: \n19; still untouched: \n31Huge page cannot be shipped out\n50The page just created is more than 18 feet tall or\n58more than 18 feet wide, so I suspect something went wrong.\n35The following box has been deleted:\n19No pages of output.\n18Output written on \n05 page\n02, \n08 bytes).\n30PDF memory size (pdf_mem_size)\n17PDF output buffer\n38pdfTeX error (invalid pdfmajorversion)\n41The pdfmajorversion must be 1 or greater.\n20I changed this to 1.\n38pdfTeX error (invalid pdfminorversion)\n44The pdfminorversion must be between 0 and 9.\n20I changed this to 4.\n14Object streams\n82\\pdfobjcompresslevel > 0 requires PDF-1.5 or greater. Object streams disabled now.\n05%PDF-\n05setup\n67PDF version cannot be changed after data is written to the PDF file\n04.pdf\n09file size\n62File size exceeds architectural limits (pdf_gone wraps around)\n18/Length           \n20/Filter /FlateDecode\n02>>\n06stream\n09endstream\n12pdfTeX error\n14pdfTeX warning\n24PDF object stream buffer\n06tokens\n53tokens_to_string() called while selector = new_string\n10arithmetic\n15divided by zero\n14number too big\n081 0 0 1 \n03 cm\n04)]TJ\n07 0 0 1 \n03 Tm\n03 Td\n36Primitive \\pdfmovechars is obsolete.\n14font expansion\n51auto expansion is only possible with scalable fonts\n02/F\n03 Tf\n02BT\n05( )Tj\n02 [\n02ET\n10[]0 d 0 J \n09 w 0 0 m \n06 0 l S\n11 w 0 0 m 0 \n04 l S\n040 0 \n05 re f\n07/Rect [\n04PDF:\n04pdf:\n04SRC:\n04src:\n24Non-PDF special ignored!\n10<special> \n07direct:\n05page:\n08literal1\n45number of destination names (dest_names_size)\n27indirect objects table size\n06 0 obj\n02% \n06endobj\n02<<\n13/Type /ObjStm\n03/N \n07/First \n04 0 R\n02()\n06///...\n21adjust_interword_glue\n15g is not a glue\n39maximum internal font number (font_max)\n46number of words of font memory (font_mem_size)\n28uninitialized pdf_font_elink\n72\\pdffontexpand cannot be used this way (the base font has been expanded)\n12invalid step\n16invalid limit(s)\n10autoexpand\n68this font has been expanded by another font so it cannot be used now\n52font has been expanded with different expansion step\n51font has been expanded with different stretch limit\n50font has been expanded with different shrink limit\n58font has been expanded with different auto expansion value\n44font should be expanded before its first use\n05nolig\n16\\letterspacefont\n35font has zero em size (\\fontdimen6)\n02ls\n04FONT\n12\\pdfcopyfont\n28cannot copy an expanded font\n31cannot copy a letterspaced font\n03.vf\n02vf\n23unexpected EOF or error\n15 in local font \n17 in virtual font \n12.vf ignored.\n17checksum mismatch\n20design size mismatch\n21POST command expected\n20PRE command expected\n13wrong id byte\n26checksum mismatch in font \n11.vf ignored\n29design size mismatch in font \n22invalid character code\n22negative packet length\n22packet length too long\n33character width mismatch in font \n40more PUSHs than POPs in character packet\n46invalid packet length or DVI command in packet\n20too many local fonts\n20undefined local font\n25string of negative length\n23virtual font stack size\n33more POPs than PUSHs in character\n20improver DVI command\n40command cannot be used with virtual font\n36max level recursion of virtual fonts\n20local font not found\n19invalid DVI command\n12Color stack \n28 is not initialized for use!\n13pdfcolorstack\n13\\pdfsetmatrix\n20Unrecognized format.\n11pdfvlistout\n71\\pdfoutput can only be changed before anything is written to the output\n74\\pdfdraftmode can only be changed before anything is written to the output\n14/Type /XObject\n14/Subtype /Form\n07/BBox [\n11/FormType 1\n21/Matrix [1 0 0 1 0 0]\n09Resources\n05 0 0 \n07 0 0 cm\n09/Font << \n05 0 R \n12/XObject << \n03/Fm\n03/Im\n15/ProcSet [ /PDF\n06 /Text\n08 /ImageB\n08 /ImageC\n08 /ImageI\n02 ]\n11/Type /Page\n08Contents\n09/MediaBox\n15/MediaBox [0 0 \n07/Group \n06Parent\n10/Annots [ \n05/B [ \n11 not found.\n04ext5\n30cannot open file for embedding\n18flush_whatsit_node\n19link(p) is not null\n12/Type /Annot\n14/Subtype /Link\n03/A \n60destination has been already written (this shouldn't happen)\n03/D \n05/XYZ \n04null\n04/Fit\n06/FitH \n06/FitV \n05/FitB\n07/FitBH \n07/FitBV \n06/FitR \n17unknown dest type\n15/Type /Outlines\n05First\n04Last\n05Count\n05Title\n04Prev\n04Next\n46\\pdfdraftmode enabled, not changing output pdf\n04dest\n05name{\n03num\n64 has been referenced but does not exist, replaced by a fixed one\n10 0 R /Fit]\n14structure dest\n39 has been referenced but does not exist\n05Page \n40 has been referenced but does not exist!\n12\\pdffontattr\n06fonts \n05 and \n71 have conflicting attributes; I will ignore the attributes assigned to \n12/Type /Pages\n07/Kids [\n05Dests\n08/Names [\n09/Limits [\n14/Type /Catalog\n05Pages\n07Threads\n08Outlines\n05Names\n10OpenAction\n08/Creator\n09/Producer\n13/CreationDate\n08/ModDate\n08/Trapped\n07Creator\n03TeX\n15/Trapped /False\n15PTEX_Fullbanner\n15PTEX.Fullbanner\n18/Producer (pdfTeX-\n04xref\n020 \n09 65535 f \n09 00000 f \n09 00000 n \n11/Type /XRef\n10/Index [0 \n04Size\n06/W [1 \n03 1]\n04Root\n04Info\n07trailer\n03<< \n03 >>\n09startxref\n05%%EOF\n02to\n06spread\n76using fonts with different step of expansion in one paragraph is not allowed\n77using fonts with different limit of expansion in one paragraph is not allowed\n17invalid node type\n14margin kerning\n37invalid pointer to marginal char node\n11pre vadjust\n09Underfull\n05Loose\n16 \\hbox (badness \n38) has occurred while \\output is active\n24) in paragraph at lines \n24) in alignment at lines \n02--\n19) detected at line \n16Overfull \\hbox (\n11pt too wide\n21Tight \\hbox (badness \n05vpack\n16 \\vbox (badness \n16Overfull \\vbox (\n11pt too high\n21Tight \\vbox (badness \n02{}\n12displaystyle\n09textstyle\n11scriptstyle\n17scriptscriptstyle\n14Unknown style!\n07mathord\n06mathop\n07mathbin\n07mathrel\n08mathopen\n09mathclose\n09mathpunct\n09mathinner\n08overline\n09underline\n04left\n05right\n06middle\n06limits\n08nolimits\n20fraction, thickness \n09= default\n17, left-delimiter \n18, right-delimiter \n25 is undefined (character \n54Somewhere in the math formula just ended, you used the\n60stated character from an undefined font family. For example,\n58plain TeX doesn't allow \\it or \\sl in subscripts. Proceed,\n52and I'll try to forget that I needed that character.\n06mlist1\n06mlist2\n06mlist3\n640234000122*4000133**3**344*0400400*000000234000111*1111112341011\n06mlist4\n12 inside $$'s\n53Displays can use special alignments (like \\eqalignno)\n57only if nothing but the alignment itself is between $$'s.\n58So I've deleted the formulas that preceded this alignment.\n04span\n02cr\n04crcr\n11endtemplate\n24alignment tab character \n40Missing # inserted in alignment preamble\n50There should be exactly one # between &'s, when an\n56\\halign or \\valign is being set up. In this case you had\n47none, so I've put one in; maybe that will work.\n29Only one # is allowed per tab\n49more than one, so I'm ignoring all but the first.\n04endv\n40Extra alignment tab has been changed to \n52You have given more \\span or & marks than there were\n58in the preamble to the \\halign or \\valign now in progress.\n50So I'll assume that you meant to type \\cr instead.\n09256 spans\n06align1\n06align0\n44Infinite glue shrinkage found in a paragraph\n52The paragraph just ended includes some glue that has\n54infinite shrinkability, e.g., `\\hskip 0pt minus 1fil'.\n54Such glue doesn't belong there---it allows a paragraph\n59of any length to fit on one line. But it's safe to proceed,\n55since the offensive shrinkability has been made finite.\n09push_node\n14stack overflow\n08pop_node\n32stack underflow (internal error)\n05disc1\n05disc2\n02@@\n07: line \n03 t=\n06 -> @@\n07 via @@\n03 b=\n03 p=\n03 d=\n10@firstpass\n11@secondpass\n14@emergencypass\n09paragraph\n05disc3\n05disc4\n13line breaking\n05HYPH(\n11hyphenation\n16 will be flushed\n48Hyphenation exceptions must contain only letters\n51and hyphens. But continue; I'll forgive and forget.\n12Not a letter\n50Letters in \\hyphenation words must have \\lccode>0.\n47Proceed; I'll ignore the character I just read.\n20exception dictionary\n18pattern memory ops\n31pattern memory ops per language\n14pattern memory\n13Too late for \n08patterns\n53All patterns must be given before typesetting begins.\n04Bad \n17(See Appendix H.)\n09Nonletter\n17Duplicate pattern\n25snap node being discarded\n17discard_or_move: \n07pruning\n09vertbreak\n48Infinite glue shrinkage found in box being split\n52The box you are \\vsplitting contains some infinitely\n57shrinkable glue, e.g., `\\vss' or `\\vskip 0pt minus 1fil'.\n59Such glue doesn't belong there; but you can safely proceed,\n06vsplit\n09 needs a \n04vbox\n44The box you are trying to split is an \\hbox.\n49I can't split such a box, so I'll leave it alone.\n08pagegoal\n09pagetotal\n11pagestretch\n14pagefilstretch\n15pagefillstretch\n16pagefilllstretch\n10pageshrink\n09pagedepth\n04fill\n05filll\n17### current page:\n28 (held over for next output)\n13total height \n13 goal height \n06 adds \n03, #\n12 might split\n15%% goal height=\n12, max depth=\n38Insertions can only be added to a vbox\n40Tut tut: You're trying to \\insert into a\n41\\box register that now contains an \\hbox.\n47Proceed, and I'll discard its present contents.\n45Infinite glue shrinkage found on current page\n52The page about to be output contains some infinitely\n03 g=\n03 c=\n38Infinite glue shrinkage inserted from \n53The correction glue for page breaking with insertions\n52must have finite shrinkability. But you may proceed,\n07% split\n04 to \n15255 is not void\n53You shouldn't use \\box255 except in \\output routines.\n14Output loop---\n24 consecutive dead cycles\n57I've concluded that your \\output is awry; it never does a\n55\\shipout, so I'm shipping \\box255 out myself. Next time\n58increase \\maxdeadcycles if you want me to be more patient!\n25Unbalanced output routine\n58Your sneaky output routine has problematic {'s and/or }'s.\n41I can't handle that very well; good luck.\n33Output routine didn't use all of \n43Your \\output commands should empty \\box255,\n34e.g., by saying `\\shipout\\box255'.\n43Proceed; I'll discard its present contents.\n18Missing $ inserted\n56I've inserted a begin-math/end-math symbol since I think\n48you left one out. Proceed, with fingers crossed.\n05' in \n50Sorry, but I'm not programmed to handle this case;\n45I'll just pretend that you didn't ask for it.\n49If you're in the wrong mode, you might be able to\n58return to the right one by typing `I}' or `I$' or `I\\par'.\n04dump\n05hskip\n04hfil\n05hfill\n03hss\n07hfilneg\n05vskip\n04vfil\n05vfill\n03vss\n07vfilneg\n52I've inserted something that you may have forgotten.\n32(See the <inserted text> above.)\n48With luck, this will get me unwedged. But if you\n55really didn't forget anything, try typing `2' now; then\n56my insertion and my current dilemma will both disappear.\n06right.\n58Things are pretty mixed up, but I think the worst is over.\n12Too many }'s\n42You've closed more groups than you opened.\n51Such booboos are generally harmless, so keep going.\n10rightbrace\n22Extra }, or forgotten \n58I've deleted a group-closing symbol because it seems to be\n59spurious, as in `$x}$'. But perhaps the } is legitimate and\n59you forgot something else, as in `\\hbox{$x}'. In such cases\n58the way to recover is to insert both the forgotten and the\n40deleted material, e.g., by typing `I$}'.\n08moveleft\n09moveright\n05raise\n05lower\n04copy\n07lastbox\n04vtop\n04hbox\n07shipout\n07leaders\n08cleaders\n08xleaders\n35Leaders not followed by proper glue\n56You should say `\\leaders <box or rule><hskip or vskip>'.\n50I found the <box or rule>, but there's no suitable\n48<hskip or vskip>, so I'm ignoring these leaders.\n05tail1\n34Sorry; this \\lastbox will be void.\n58Sorry...I usually can't take things from the current page.\n37This \\lastbox will therefore be void.\n21Missing `to' inserted\n48I'm working on `\\vsplit<box number> to <dimen>';\n31will look for the <dimen> next.\n31A <box> was supposed to be here\n57I was expecting to see \\hbox or \\vbox or \\copy or \\box or\n59something like that. So you might find something missing in\n53your output. But keep trying; you can fix this later.\n06indent\n08noindent\n09quitvmode\n26' here except with leaders\n52To put a horizontal rule in an hbox or an alignment,\n56you should use \\leaders or \\hrulefill (see The TeXbook).\n10You can't \n45I'm changing to \\insert0; box 255 is special.\n03pre\n32Try `I\\vskip-\\lastskip' instead.\n31Try `I\\kern-\\lastkern' instead.\n46Perhaps you can make the output routine do it.\n09unpenalty\n06unkern\n06unskip\n06unhbox\n07unhcopy\n06unvbox\n07unvcopy\n34Incompatible list can't be unboxed\n35Sorry, Pandora. (You sneaky devil.)\n58I refuse to unbox an \\hbox in vertical mode or vice versa.\n40And I can't open any boxes in math mode.\n13Illegal math \n54Sorry: The third part of a discretionary break must be\n57empty, in math formulas. I had to delete your third part.\n30Discretionary list is too long\n50Wow---I never thought anybody would tweak me here.\n56You can't seriously need such a huge discretionary list?\n27Improper discretionary list\n54Discretionary lists must contain only boxes and kerns.\n53The following discretionary sublist has been deleted:\n18Missing } inserted\n45I've put in what seems to be necessary to fix\n44the current column of the current alignment.\n43Try to go on, since this might almost work.\n10Misplaced \n55I can't figure out why you would want to use a tab mark\n50here. If you just want an ampersand, the remedy is\n52simple: Just type `I\\&' now. But if some right brace\n52up above has ended a previous alignment prematurely,\n52you're probably due for more error messages, and you\n57might try typing `S' now just to see what is salvageable.\n57or \\cr or \\span just now. If something like a right brace\n46I expect to see \\noalign only after the \\cr of\n49an alignment. Proceed, and I'll ignore this case.\n56I expect to see \\omit only after tab marks or the \\cr of\n53I'm guessing that you meant to end an alignment here.\n50I'm ignoring this, since I wasn't doing a \\csname.\n04eqno\n05leqno\n13displaylimits\n42Limit controls must follow a math operator\n57I'm ignoring this misplaced \\limits or \\nolimits command.\n30Missing delimiter (. inserted)\n52I was expecting to see something like `(' or `\\{' or\n55`\\}' here. If you typed, e.g., `{' instead of `\\{', you\n57should probably delete the `{' by typing `1' now, so that\n52braces don't get unbalanced. Otherwise just proceed.\n54Acceptable delimiters are characters whose \\delcode is\n58nonnegative, or you can use `\\delimiter <delimiter code>'.\n11Please use \n25 for accents in math mode\n55I'm changing \\accent to \\mathaccent here; wish me luck.\n59(Accents are not the same in formulas as they are in text.)\n18Double superscript\n43I treat `x^1^2' essentially like `x^1{}^2'.\n16Double subscript\n43I treat `x_1_2' essentially like `x_1{}_2'.\n05above\n04over\n04atop\n15abovewithdelims\n14overwithdelims\n14atopwithdelims\n35Ambiguous; you need another { and }\n55I'm ignoring this fraction specification, since I don't\n52know whether a construction like `x \\over y \\over z'\n53means `{x \\over y} \\over z' or `x \\over {y \\over z}'.\n50I'm ignoring a \\middle that had no matching \\left.\n49I'm ignoring a \\right that had no matching \\left.\n47Math formula deleted: Insufficient symbol fonts\n50Sorry, but I can't typeset math unless \\textfont 2\n50and \\scriptfont 2 and \\scriptscriptfont 2 have all\n50the \\fontdimen values needed in math symbol fonts.\n50Math formula deleted: Insufficient extension fonts\n50Sorry, but I can't typeset math unless \\textfont 3\n50and \\scriptfont 3 and \\scriptscriptfont 3 have all\n53the \\fontdimen values needed in math extension fonts.\n31Display math should end with $$\n59The `$' that I just saw supposedly matches a previous `$$'.\n49So I shall assume that you typed `$$' both times.\n07display\n19Missing $$ inserted\n04long\n05outer\n06global\n03def\n04gdef\n04edef\n04xdef\n06prefix\n29You can't use a prefix with `\n55I'll pretend you didn't say \\long or \\outer or \\global.\n69I'll pretend you didn't say \\long or \\outer or \\global or \\protected.\n06' or `\n49I'll pretend you didn't say \\long or \\outer here.\n63I'll pretend you didn't say \\long or \\outer or \\protected here.\n09protected\n08' with `\n33Missing control sequence inserted\n52Please don't say `\\def cs{...}', say `\\def\\cs{...}'.\n59I've inserted an inaccessible control sequence so that your\n60definition will be completed without mixing me up too badly.\n53You can recover graciously from this error, if you're\n42careful; see exercise 27.2 in The TeXbook.\n12inaccessible\n03let\n09futurelet\n07chardef\n11mathchardef\n08countdef\n08dimendef\n07skipdef\n09muskipdef\n07toksdef\n44You should have said `\\read<number> to \\cs'.\n34I'm going to look for the \\cs now.\n14Invalid code (\n29), should be in the range 0..\n21), should be at most \n54I'm going to use 0 instead of that illegal code value.\n02by\n19Arithmetic overflow\n50I can't carry out that multiplication or division,\n33since the result is out of range.\n55I'm forgetting what you said and not changing anything.\n57Sorry, \\setbox is not allowed after \\halign in a display,\n45or between \\accent and an accented character.\n16Bad space factor\n47I allow only values in the range 1..32767 here.\n37I allow only nonnegative values here.\n37Patterns can be loaded only by INITEX\n10hyphenchar\n08skewchar\n06lpcode\n06rpcode\n06efcode\n07tagcode\n08knbscode\n08stbscode\n08shbscode\n08knbccode\n08knaccode\n14pdfnoligatures\n02at\n06scaled\n20Improper `at' size (\n21pt), replaced by 10pt\n50I can only handle fonts at positive sizes that are\n56less than 2048pt, so I've changed what you said to 10pt.\n12select font \n13errorstopmode\n06openin\n07closein\n07message\n10errmessage\n31(That was another \\errmessage.)\n50This error message was generated by an \\errmessage\n43command, so I can't give any explicit help.\n54Pretend that you're Hercule Poirot: Examine all clues,\n41and deduce the truth by order and method.\n09lowercase\n09uppercase\n04show\n07showbox\n07showthe\n09showlists\n57This isn't an error message; I'm just \\showing something.\n46Type `I\\show...' to show more (e.g., \\show\\cs,\n43\\showthe\\count10, \\showbox255, \\showlists).\n54And type `I\\tracingonline=1\\show...' to show boxes and\n57lists on your terminal as well as in the transcript file.\n02> \n09undefined\n05macro\n17outer endtemplate\n06> \\box\n02OK\n26 (see the transcript file)\n09 (INITEX)\n29You can't dump inside a group\n24`{...\\dump}' is a no-no.\n25 strings of total length \n43 memory locations dumped; current usage is \n30 multiletter control sequences\n24 words of font info for \n15 preloaded font\n05\\font\n22 hyphenation exception\n27Hyphenation trie of length \n05 has \n03 op\n08 out of \n14 for language \n23 words of pdfTeX memory\n17 indirect objects\n19 (preloaded format=\n16format file name\n26Beginning to dump on file \n55 ==> Fatal error occurred, no output PDF file produced!\n22Transcript written on \n02 )\n13end occurred \n24inside a group at level \n05when \n09 on line \n16 was incomplete)\n52(see the transcript file for additional information)\n35(\\dump is performed only by INITEX)\n21debug # (-1 to exit):\n07openout\n08closeout\n07special\n09immediate\n11setlanguage\n10pdfliteral\n12pdfsetmatrix\n07pdfsave\n10pdfrestore\n06pdfobj\n09pdfrefobj\n08pdfxform\n11pdfrefxform\n09pdfximage\n12pdfrefximage\n08pdfannot\n12pdfstartlink\n10pdfendlink\n10pdfoutline\n07pdfdest\n09pdfthread\n14pdfstartthread\n12pdfendthread\n10pdfsavepos\n15pdfsnaprefpoint\n08pdfsnapy\n12pdfsnapycomp\n07pdfinfo\n10pdfcatalog\n08pdfnames\n15pdfincludechars\n11pdffontattr\n10pdfmapfile\n10pdfmapline\n10pdftrailer\n12pdftrailerid\n13pdfresettimer\n16pdfsetrandomseed\n13pdffontexpand\n17pdfglyphtounicode\n21pdfnobuiltintounicode\n19pdfinterwordspaceon\n20pdfinterwordspaceoff\n12pdffakespace\n17pdfrunninglinkoff\n16pdfrunninglinkon\n12pdfspacefont\n20[unknown extension!]\n04ext1\n41not allowed in DVI mode (\\pdfoutput <= 0)\n54not allowed in DVI mode (\\pdfoutput <= 0); ignoring it\n11\\pdfliteral\n14\\pdfcolorstack\n27Unknown color stack number \n63Allocate and initialize a color stack with \\\\pdfcolorstackinit.\n36I'll use default color stack 0 here.\n30Proceed, with fingers crossed.\n35Invalid negative color stack number\n03set\n04push\n03pop\n07current\n29Color stack action is missing\n40The expected actions for \\pdfcolorstack:\n27    set, push, pop, current\n36I'll ignore the color stack command.\n08\\pdfsave\n11\\pdfrestore\n07\\pdfobj\n13reserveobjnum\n09useobjnum\n35invalid object number being ignored\n04attr\n29cannot find referenced object\n10\\pdfrefobj\n09\\pdfxform\n09resources\n40\\pdfxform cannot be used with a void box\n12\\pdfrefxform\n34too large image resolution ignored\n24invalid image dimensions\n34too small image resolution ignored\n08mediabox\n07cropbox\n08bleedbox\n07trimbox\n06artbox\n05named\n10colorspace\n13PDF inclusion\n77Primitive \\pdfoptionalwaysusepdfpagebox is obsolete; use \\pdfpagebox instead.\n92Primitive \\pdfoptionpdfinclusionerrorlevel is obsolete; use \\pdfinclusionerrorlevel instead.\n64Primitive \\pdfforcepagebox is obsolete; use \\pdfpagebox instead.\n10\\pdfximage\n13\\pdfrefximage\n04user\n04goto\n06thread\n19action type missing\n06struct\n42only GoTo action can be used with `struct'\n04name\n31num identifier must be positive\n23identifier type missing\n40only GoTo action can be used with `page'\n28page number must be positive\n55`goto' option cannot be used with both `file' and `num'\n09newwindow\n11nonewwindow\n68`newwindow'/`nonewwindow' must be used with `goto' and `file' option\n09\\pdfannot\n21invalid object number\n13\\pdfstartlink\n45\\pdfstartlink cannot be used in vertical mode\n11\\pdfendlink\n43\\pdfendlink cannot be used in vertical mode\n11\\pdfoutline\n38destination with the same identifier (\n02) \n08\\pdfdest\n34struct identifier must be positive\n03xyz\n04zoom\n05fitbh\n05fitbv\n04fitb\n04fith\n04fitv\n04fitr\n03fit\n24destination type missing\n04ext4\n40has been already used, duplicate ignored\n10\\pdfthread\n15\\pdfstartthread\n13\\pdfendthread\n16\\pdfsnaprefpoint\n18negative snap glue\n09\\pdfsnapy\n13\\pdfsnapycomp\n08\\pdfinfo\n11\\pdfcatalog\n10openaction\n23duplicate of openaction\n09\\pdfnames\n11\\pdftrailer\n13\\pdftrailerid\n16\\pdfincludechars\n11\\pdfmapfile\n11\\pdfmapline\n22\\pdfnobuiltintounicode\n20\\pdfinterwordspaceon\n21\\pdfinterwordspaceoff\n13\\pdffakespace\n18\\pdfrunninglinkoff\n17\\pdfrunninglinkon\n13\\pdfspacefont\n08/Title (\n12destination \n08/R [0 0 \n06/I << \n08 shipout\n12 (hyphenmin \n07 direct\n08literal2\n14pdfcolorstack \n05 set \n06 push \n04 pop\n08 current\n05 attr\n07 stream\n05 file\n07 action\n05 user\n10 goto name\n09 goto num\n12 thread name\n11 thread num\n10displaying\n19unknown action type\n07 struct\n05 name\n04 num\n05 zoom\n08unknown!\n08whatsit?\n04ext2\n04ext3\n08endwrite\n24Unbalanced write command\n59On this page there's a \\write with fewer real {'s than }'s.\n29pdf node ended up in DVI mode\n16output file name\n08\\openout\n04 = `\n54`\\pdfobj reserveobjnum' cannot be used with \\immediate\n11pdftexspace\n03/F \n11/NewWindow \n05true \n06false \n13/S /GoTo /D [\n14/S /GoToR /D [\n09/S /GoTo \n10/S /GoToR \n11/S /Thread \n02SD\n04/SD \n37annotations cannot be inside an XForm\n19pdf link stack size\n42link annotations cannot be inside an XForm\n61pdf_link_stack empty, \\pdfendlink used without \\pdfstartlink?\n66\\pdfendlink ended up in different nesting level than \\pdfstartlink\n33threads cannot be inside an XForm\n70\\pdfendthread ended up in different nesting level than \\pdfstartthread\n38destinations cannot be inside an XForm\n03 Do\n08snapping\n38invalid parameter value for gap_amount\n15snap ref pos = \n12snap glue = \n13gap amount = \n17stretch amount = \n16shrink amount = \n13last point = \n12cur point = \n13next point = \n08get_vpos\n41invalid parameter value for do_snapy_comp\n23do_snapy_comp: tmp_v = \n23do_snapy_comp: cur_v = \n19do_snapy_comp: g = \n20do_snapy_comp: g2 = \n18do_snapy: count = \n18do_snapy: cur_v = \n23do_snapy: final skip = \n29do_snapy: cur_v after snap = \n31\\pdfstartlink ended up in vlist\n29\\pdfendlink ended up in vlist\n33\\pdfstartthread ended up in hlist\n31\\pdfendthread ended up in hlist\n12lastnodetype\n11eTeXversion\n53Sorry, this optional e-TeX feature has been disabled.\n08everyeof\n14tracingassigns\n13tracinggroups\n10tracingifs\n17tracingscantokens\n14tracingnesting\n19predisplaydirection\n11lastlinefit\n15savingvdiscards\n15savinghyphcodes\n20ignoreprimitiveerror\n12bottom level\n05semi \n06simple\n09adjusted \n03no \n05align\n04disc\n07 choice\n06 shift\n05 left\n14 group (level \n08leaving \n09entering \n17currentgrouplevel\n16currentgrouptype\n14currentiflevel\n13currentiftype\n15currentifbranch\n10fontcharwd\n10fontcharht\n10fontchardp\n10fontcharic\n14parshapelength\n14parshapeindent\n13parshapedimen\n10showgroups\n11align entry\n10showtokens\n10unexpanded\n10detokenize\n07showifs\n17 entered on line \n22no active conditionals\n10### level \n15interactionmode\n20Bad interaction mode\n43Modes are 0=batch, 1=nonstop, 2=scroll, and\n483=errorstop. Proceed, and I'll ignore this case.\n11TeXXeTstate\n06beginL\n04endL\n06beginR\n04endR\n09, display\n03LR1\n24\\endL or \\endR problem (\n10 missing, \n06 extra\n03LR2\n03LR3\n03LR4\n10scantokens\n02( \n08readline\n09ifdefined\n08ifcsname\n10iffontchar\n10ifincsname\n11ifpdfabsnum\n11ifpdfabsdim\n10' before `\n16Warning: end of \n20 of a different file\n26Warning: end of file when \n14 is incomplete\n07numexpr\n07dimexpr\n08glueexpr\n06muexpr\n15expansion depth\n33I can't evaluate this expression,\n33Missing ) inserted for expression\n58I was expecting to see `+', `-', `*', `/', or `)'. Didn't.\n16gluestretchorder\n15glueshrinkorder\n11gluestretch\n10glueshrink\n08mutoglue\n08gluetomu\n05marks\n08topmarks\n10firstmarks\n08botmarks\n15splitfirstmarks\n13splitbotmarks\n46A register number must be between 0 and 32767.\n03 s=\n03 a=\n12pagediscards\n13splitdiscards\n18interlinepenalties\n13clubpenalties\n14widowpenalties\n21displaywidowpenalties\n*245263748\n";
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
    pub etex_aux_field: i32,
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
            etex_aux_field: 0,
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
#[derive(Clone, Copy)]
pub struct ObjEntry {
    pub int0: i32,
    pub int1: i32,
    pub int2: i32,
    pub int3: i32,
    pub int4: i32,
}
impl Zero for ObjEntry {
    fn zero() -> Self {
        ObjEntry {
            int0: 0,
            int1: 0,
            int2: 0,
            int3: 0,
            int4: 0,
        }
    }
}
#[derive(Clone, Copy)]
pub struct VfStackRecord {
    pub stack_h: i32,
    pub stack_v: i32,
    pub stack_w: i32,
    pub stack_x: i32,
    pub stack_y: i32,
    pub stack_z: i32,
}
impl Zero for VfStackRecord {
    fn zero() -> Self {
        VfStackRecord {
            stack_h: 0,
            stack_v: 0,
            stack_w: 0,
            stack_x: 0,
            stack_y: 0,
            stack_z: 0,
        }
    }
}
#[derive(Clone, Copy)]
pub struct DestNameEntry {
    pub objname: i32,
    pub objnum: i32,
}
impl Zero for DestNameEntry {
    fn zero() -> Self {
        DestNameEntry {
            objname: 0,
            objnum: 0,
        }
    }
}
#[derive(Clone, Copy)]
pub struct PdfLinkStackRecord {
    pub nesting_level: i32,
    pub link_node: i32,
    pub ref_link_node: i32,
}
impl Zero for PdfLinkStackRecord {
    fn zero() -> Self {
        PdfLinkStackRecord {
            nesting_level: 0,
            link_node: 0,
            ref_link_node: 0,
        }
    }
}
pub trait External {
    fn missing(&mut self, routine: &str) -> !;
    fn escapestring(&mut self, s: i32) {
        self.missing("escapestring")
    }
    fn escapename(&mut self, s: i32) {
        self.missing("escapename")
    }
    fn escapehex(&mut self, s: i32) {
        self.missing("escapehex")
    }
    fn unescapehex(&mut self, s: i32) {
        self.missing("unescapehex")
    }
    fn getcreationdate(&mut self) {
        self.missing("getcreationdate")
    }
    fn getfilemoddate(&mut self, s: i32) {
        self.missing("getfilemoddate")
    }
    fn getfilesize(&mut self, s: i32) {
        self.missing("getfilesize")
    }
    fn getfiledump(&mut self, s: i32, pos: i32, len: i32) {
        self.missing("getfiledump")
    }
    fn getmd5sum(&mut self, s: i32, is_file: bool) {
        self.missing("getmd5sum")
    }
    fn matchstrings(&mut self, s: i32, t: i32, subcount: i32, icase: bool) {
        self.missing("matchstrings")
    }
    fn getmatch(&mut self, i: i32) {
        self.missing("getmatch")
    }
    fn init_start_time(&mut self) {
        self.missing("init_start_time")
    }
    fn seconds_and_micros(&mut self, s: &mut i32, m: &mut i32) {
        self.missing("seconds_and_micros")
    }
    fn ext_xn_over_d(&mut self, x: i32, n: i32, d: i32) -> i32 {
        self.missing("ext_xn_over_d")
    }
    fn pdfassert(&mut self, b: bool) {
        self.missing("pdfassert")
    }
    fn write_pdf(&mut self, a: i32, b: i32) {
        self.missing("write_pdf")
    }
    fn write_zip(&mut self, finish: bool) {
        self.missing("write_zip")
    }
    fn write_stream_length(&mut self, len: i32, at: i32) {
        self.missing("write_stream_length")
    }
    fn remove_pdffile(&mut self) {
        self.missing("remove_pdffile")
    }
    fn garbage_warning(&mut self) {
        self.missing("garbage_warning")
    }
    fn libpdffinish(&mut self) {
        self.missing("libpdffinish")
    }
    fn set_job_id(&mut self, y: i32, m: i32, d: i32, t: i32) {
        self.missing("set_job_id")
    }
    fn get_resname_prefix(&mut self) -> i32 {
        self.missing("get_resname_prefix")
    }
    fn print_creation_date(&mut self) {
        self.missing("print_creation_date")
    }
    fn print_mod_date(&mut self) {
        self.missing("print_mod_date")
    }
    fn print_id(&mut self, s: i32) {
        self.missing("print_ID")
    }
    fn print_id_alt(&mut self, t: i32) {
        self.missing("print_ID_alt")
    }
    fn avl_put_obj(&mut self, objnum: i32, t: i32) {
        self.missing("avl_put_obj")
    }
    fn avl_find_obj(&mut self, t: i32, i: i32, byname: bool) -> i32 {
        self.missing("avl_find_obj")
    }
    fn pdf_init_map_file(&mut self) {
        self.missing("pdf_init_map_file")
    }
    fn pdfmapfile(&mut self, t: i32) {
        self.missing("pdfmapfile")
    }
    fn pdfmapline(&mut self, t: i32) {
        self.missing("pdfmapline")
    }
    fn pdfmaplinesp(&mut self) {
        self.missing("pdfmaplinesp")
    }
    fn hasfmentry(&mut self, f: i32) -> bool {
        self.missing("hasfmentry")
    }
    fn isscalable(&mut self, f: i32) -> bool {
        self.missing("isscalable")
    }
    fn hasspacechar(&mut self, f: i32) -> bool {
        self.missing("hasspacechar")
    }
    fn do_pdf_font(&mut self, k: i32, f: i32) {
        self.missing("do_pdf_font")
    }
    fn write_fontstuff(&mut self) {
        self.missing("write_fontstuff")
    }
    fn get_pk_char_width(&mut self, f: i32, w: i32) -> i32 {
        self.missing("get_pk_char_width")
    }
    fn def_tounicode(&mut self, glyph: i32, unistr: i32) {
        self.missing("def_tounicode")
    }
    fn dumptounicode(&mut self) {
        self.missing("dumptounicode")
    }
    fn undumptounicode(&mut self) {
        self.missing("undumptounicode")
    }
    fn allocvffnts(&mut self) {
        self.missing("allocvffnts")
    }
    fn new_vf_packet(&mut self, f: i32) -> i32 {
        self.missing("new_vf_packet")
    }
    fn storepacket(&mut self, f: i32, c: i32, s: i32) {
        self.missing("storepacket")
    }
    fn start_packet(&mut self, f: i32, c: i32) {
        self.missing("start_packet")
    }
    fn packet_byte(&mut self) -> i32 {
        self.missing("packet_byte")
    }
    fn push_packet_state(&mut self) {
        self.missing("push_packet_state")
    }
    fn pop_packet_state(&mut self) {
        self.missing("pop_packet_state")
    }
    fn read_image(
        &mut self,
        s: i32,
        page_num: i32,
        page_name: i32,
        colorspace: i32,
        pagebox: i32,
        major: i32,
        minor: i32,
        inclusion_errorlevel: i32,
    ) -> i32 {
        self.missing("read_image")
    }
    fn write_image(&mut self, img: i32) {
        self.missing("write_image")
    }
    fn delete_image(&mut self, img: i32) {
        self.missing("delete_image")
    }
    fn update_image_procset(&mut self, img: i32) {
        self.missing("update_image_procset")
    }
    fn check_image_b(&mut self, procset: i32) -> bool {
        self.missing("check_image_b")
    }
    fn check_image_c(&mut self, procset: i32) -> bool {
        self.missing("check_image_c")
    }
    fn check_image_i(&mut self, procset: i32) -> bool {
        self.missing("check_image_i")
    }
    fn image_width(&mut self, img: i32) -> i32 {
        self.missing("image_width")
    }
    fn image_height(&mut self, img: i32) -> i32 {
        self.missing("image_height")
    }
    fn image_x_res(&mut self, img: i32) -> i32 {
        self.missing("image_x_res")
    }
    fn image_y_res(&mut self, img: i32) -> i32 {
        self.missing("image_y_res")
    }
    fn image_pages(&mut self, img: i32) -> i32 {
        self.missing("image_pages")
    }
    fn image_rotate(&mut self, img: i32) -> i32 {
        self.missing("image_rotate")
    }
    fn image_colordepth(&mut self, img: i32) -> i32 {
        self.missing("image_colordepth")
    }
    fn epdf_orig_x(&mut self, img: i32) -> i32 {
        self.missing("epdf_orig_x")
    }
    fn epdf_orig_y(&mut self, img: i32) -> i32 {
        self.missing("epdf_orig_y")
    }
    fn is_pdf_image(&mut self, img: i32) -> bool {
        self.missing("is_pdf_image")
    }
    fn is_png_image(&mut self, img: i32) -> bool {
        self.missing("is_png_image")
    }
    fn get_image_group_ref(&mut self, img: i32) -> i32 {
        self.missing("get_image_group_ref")
    }
    fn set_image_group_ref(&mut self, img: i32, value: i32) {
        self.missing("set_image_group_ref")
    }
    fn dumpimagemeta(&mut self) {
        self.missing("dumpimagemeta")
    }
    fn undumpimagemeta(&mut self, major: i32, minor: i32, inclusion_errorlevel: i32) {
        self.missing("undumpimagemeta")
    }
    fn flush_jbig2_page0_objects(&mut self) {
        self.missing("flush_jbig2_page0_objects")
    }
    fn newcolorstack(&mut self, s: i32, literal_mode: i32, page_start: bool) -> i32 {
        self.missing("newcolorstack")
    }
    fn colorstackused(&mut self) -> i32 {
        self.missing("colorstackused")
    }
    fn colorstackset(&mut self, colstack_no: i32, s: i32) -> i32 {
        self.missing("colorstackset")
    }
    fn colorstackpush(&mut self, colstack_no: i32, s: i32) -> i32 {
        self.missing("colorstackpush")
    }
    fn colorstackpop(&mut self, colstack_no: i32) -> i32 {
        self.missing("colorstackpop")
    }
    fn colorstackcurrent(&mut self, colstack_no: i32) -> i32 {
        self.missing("colorstackcurrent")
    }
    fn colorstackskippagestart(&mut self, colstack_no: i32) -> i32 {
        self.missing("colorstackskippagestart")
    }
    fn checkpdfsave(&mut self, h: i32, v: i32) {
        self.missing("checkpdfsave")
    }
    fn checkpdfrestore(&mut self, h: i32, v: i32) {
        self.missing("checkpdfrestore")
    }
    fn pdfshipoutbegin(&mut self, shipping_page: bool) {
        self.missing("pdfshipoutbegin")
    }
    fn pdfshipoutend(&mut self, shipping_page: bool) {
        self.missing("pdfshipoutend")
    }
    fn pdfsetmatrix(&mut self, s: i32, h: i32, v: i32) -> i32 {
        self.missing("pdfsetmatrix")
    }
    fn matrixused(&mut self) -> bool {
        self.missing("matrixused")
    }
    fn matrixtransformrect(&mut self, llx: i32, lly: i32, urx: i32, ury: i32) {
        self.missing("matrixtransformrect")
    }
    fn matrixrecalculate(&mut self, urx: i32) {
        self.missing("matrixrecalculate")
    }
    fn getllx(&mut self) -> i32 {
        self.missing("getllx")
    }
    fn getlly(&mut self) -> i32 {
        self.missing("getlly")
    }
    fn geturx(&mut self) -> i32 {
        self.missing("geturx")
    }
    fn getury(&mut self) -> i32 {
        self.missing("getury")
    }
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
    /// §20
    pub name_is_local: bool,
    /// Specifies conversion of input characters.
    ///
    /// §26
    pub xord: Box<[u8]>,
    /// Specifies conversion of output characters.
    ///
    /// §26
    pub xchr: Box<[u8]>,
    /// On some systems this may be a `record` variable.
    ///
    /// §32
    pub name_of_file: Box<[u8]>,
    /// This many characters are actually relevant in `name_of_file` (the rest are blank).
    ///
    /// §32
    pub name_length: i32,
    /// Lines of characters being read.
    ///
    /// §36
    pub buffer: Box<[u8]>,
    /// The first unused position in `buffer`.
    ///
    /// §36
    pub first: i32,
    /// End of the line just input to `buffer`.
    ///
    /// §36
    pub last: i32,
    /// Largest index used in `buffer`.
    ///
    /// §36
    pub max_buf_stack: i32,
    /// The terminal as an input file.
    ///
    /// §38
    pub term_in: TextFile,
    /// The terminal as an output file.
    ///
    /// §38
    pub term_out: TextFile,
    /// The characters.
    ///
    /// §45
    pub str_pool: Box<[u8]>,
    /// The starting pointers.
    ///
    /// §45
    pub str_start: Box<[i32]>,
    /// First unused position in `str_pool`.
    ///
    /// §45
    pub pool_ptr: i32,
    /// Number of the current string being created.
    ///
    /// §45
    pub str_ptr: i32,
    /// The starting value of `pool_ptr`.
    ///
    /// §45
    pub init_pool_ptr: i32,
    /// The starting value of `str_ptr`.
    ///
    /// §45
    pub init_str_ptr: i32,
    /// The string-pool file output by `TANGLE`.
    ///
    /// §56
    pub pool_file: TextFile,
    /// Transcript of TeX session.
    ///
    /// §60
    pub log_file: TextFile,
    /// Where to print a message.
    ///
    /// §60
    pub selector: i32,
    /// Digits in a number being output.
    ///
    /// §60
    pub dig: Box<[u8]>,
    /// The number of characters recently printed.
    ///
    /// §60
    pub tally: i32,
    /// The number of characters on the current terminal line.
    ///
    /// §60
    pub term_offset: i32,
    /// The number of characters on the current file line.
    ///
    /// §60
    pub file_offset: i32,
    /// Circular buffer for pseudoprinting.
    ///
    /// §60
    pub trick_buf: Box<[u8]>,
    /// Threshold for pseudoprinting, explained later.
    ///
    /// §60
    pub trick_count: i32,
    /// Another variable for pseudoprinting.
    ///
    /// §60
    pub first_count: i32,
    /// Current level of interaction.
    ///
    /// §79
    pub interaction: i32,
    /// Is it safe for `error` to call `get_token`?
    ///
    /// §82
    pub deletions_allowed: bool,
    /// Is it safe to do a `\setbox` assignment?
    ///
    /// §82
    pub set_box_allowed: bool,
    /// Has the source input been clean so far?
    ///
    /// §82
    pub history: i32,
    /// The number of scrolled errors since the last paragraph ended.
    ///
    /// §82
    pub error_count: i32,
    /// Helps for the next `error`.
    ///
    /// §85
    pub help_line: Box<[i32]>,
    /// The number of help lines present.
    ///
    /// §85
    pub help_ptr: i32,
    /// Should the `err_help` list be shown?
    ///
    /// §85
    pub use_err_help: bool,
    /// Should TeX pause for instructions?
    ///
    /// §102
    pub interrupt: i32,
    /// How deep the recursion is now.
    ///
    /// §102
    pub expand_depth_count: i32,
    /// Should interrupts be observed?
    ///
    /// §102
    pub ok_to_interrupt: bool,
    /// Has arithmetic overflow occurred recently?
    ///
    /// §110
    pub arith_error: bool,
    /// Amount subtracted to get an exact division.
    ///
    /// §110
    pub remainder: i32,
    /// The last 55 random values generated.
    ///
    /// §116
    pub randoms: Box<[i32]>,
    /// The number of unused `randoms`.
    ///
    /// §116
    pub j_random: i32,
    /// The default random seed.
    ///
    /// §116
    pub random_seed: i32,
    /// Powers of two.
    ///
    /// §123
    pub two_to_the: Box<[i32]>,
    /// Special logarithms.
    ///
    /// §123
    pub spec_log: Box<[i32]>,
    /// A pointer variable for occasional emergency use.
    ///
    /// §139
    pub temp_ptr: i32,
    /// The big dynamic storage area.
    ///
    /// §140
    pub mem: Box<[MemoryWord]>,
    /// The largest location of variable-size memory in use.
    ///
    /// §140
    pub lo_mem_max: i32,
    /// The smallest location of one-word memory in use.
    ///
    /// §140
    pub hi_mem_min: i32,
    /// How much memory is in use.
    ///
    /// §141
    pub var_used: i32,
    /// How much memory is in use.
    ///
    /// §141
    pub dyn_used: i32,
    /// Head of the list of available one-word nodes.
    ///
    /// §142
    pub avail: i32,
    /// The last one-word node used in `mem`.
    ///
    /// §142
    pub mem_end: i32,
    /// Points to some node in the list of empties.
    ///
    /// §148
    pub rover: i32,
    /// An internal font number.
    ///
    /// §197
    pub font_in_short_display: i32,
    /// Maximum nesting depth in box displays.
    ///
    /// §205
    pub depth_threshold: i32,
    /// Maximum number of items shown at the same list level.
    ///
    /// §205
    pub breadth_max: i32,
    /// §237
    pub nest: Box<[ListStateRecord]>,
    /// First unused location of `nest`.
    ///
    /// §237
    pub nest_ptr: i32,
    /// Maximum of `nest_ptr` when pushing.
    ///
    /// §237
    pub max_nest_stack: i32,
    /// The “top” semantic state.
    ///
    /// §237
    pub cur_list: ListStateRecord,
    /// Most recent mode shown by `\tracingcommands`.
    ///
    /// §237
    pub shown_mode: i32,
    /// Save `tail` so we can examine whether we have an auto kern before a glue.
    ///
    /// §237
    pub save_tail: i32,
    /// Value of `tail` before the last call to `tail_append`.
    ///
    /// §237
    pub prev_tail: i32,
    /// §270
    pub old_setting: i32,
    /// For `print_ignored_err`.
    ///
    /// §270
    pub old_selector_ignored_err: i32,
    /// Date and time supplied by external system.
    ///
    /// §270
    pub sys_time: i32,
    /// Date and time supplied by external system.
    ///
    /// §270
    pub sys_day: i32,
    /// Date and time supplied by external system.
    ///
    /// §270
    pub sys_month: i32,
    /// Date and time supplied by external system.
    ///
    /// §270
    pub sys_year: i32,
    /// §277
    pub eqtb: Box<[MemoryWord]>,
    /// §277
    pub xeq_level: Box<[u16]>,
    /// The hash table.
    ///
    /// §280
    pub hash: Box<[TwoHalves]>,
    /// Allocation pointer for `hash`.
    ///
    /// §280
    pub hash_used: i32,
    /// Are new identifiers legal?
    ///
    /// §280
    pub no_new_control_sequence: bool,
    /// Total number of known identifiers.
    ///
    /// §280
    pub cs_count: i32,
    /// The primitives table.
    ///
    /// §281
    pub prim: Box<[TwoHalves]>,
    /// Allocation pointer for `prim`.
    ///
    /// §281
    pub prim_used: i32,
    /// §299
    pub save_stack: Box<[MemoryWord]>,
    /// First unused entry on `save_stack`.
    ///
    /// §299
    pub save_ptr: i32,
    /// Maximum usage of save stack.
    ///
    /// §299
    pub max_save_stack: i32,
    /// Current nesting level for groups.
    ///
    /// §299
    pub cur_level: i32,
    /// Current group type.
    ///
    /// §299
    pub cur_group: i32,
    /// Where the current level begins.
    ///
    /// §299
    pub cur_boundary: i32,
    /// If nonzero, this magnification should be used henceforth.
    ///
    /// §314
    pub mag_set: i32,
    /// Current command set by `get_next`.
    ///
    /// §325
    pub cur_cmd: i32,
    /// Operand of current command.
    ///
    /// §325
    pub cur_chr: i32,
    /// Control sequence found here, zero if none found.
    ///
    /// §325
    pub cur_cs: i32,
    /// Packed representative of `cur_cmd` and `cur_chr`.
    ///
    /// §325
    pub cur_tok: i32,
    /// §329
    pub input_stack: Box<[InStateRecord]>,
    /// First unused location of `input_stack`.
    ///
    /// §329
    pub input_ptr: i32,
    /// Largest value of `input_ptr` when pushing.
    ///
    /// §329
    pub max_in_stack: i32,
    /// The “top” input state, according to convention (1).
    ///
    /// §329
    pub cur_input: InStateRecord,
    /// The number of lines in the buffer, less one.
    ///
    /// §332
    pub in_open: i32,
    /// The number of open text files.
    ///
    /// §332
    pub open_parens: i32,
    /// §332
    pub input_file: Box<[TextFile]>,
    /// Current line number in the current source file.
    ///
    /// §332
    pub line: i32,
    /// §332
    pub line_stack: Box<[i32]>,
    /// Can a subfile end now?
    ///
    /// §333
    pub scanner_status: i32,
    /// Identifier relevant to non-`normal` scanner status.
    ///
    /// §333
    pub warning_index: i32,
    /// Reference count of token list being defined.
    ///
    /// §333
    pub def_ref: i32,
    /// Token list pointers for parameters.
    ///
    /// §336
    pub param_stack: Box<[i32]>,
    /// First unused entry in `param_stack`.
    ///
    /// §336
    pub param_ptr: i32,
    /// Largest value of `param_ptr`, will be `<=param_size+9`.
    ///
    /// §336
    pub max_param_stack: i32,
    /// Group level with respect to current alignment.
    ///
    /// §337
    pub align_state: i32,
    /// Shallowest level shown by `show_context`.
    ///
    /// §338
    pub base_ptr: i32,
    /// Location of ‘`\par`’ in `eqtb`.
    ///
    /// §361
    pub par_loc: i32,
    /// Token representing ‘`\par`’.
    ///
    /// §361
    pub par_token: i32,
    /// Should the next `\input` be aborted early?
    ///
    /// §389
    pub force_eof: bool,
    /// §395
    pub is_in_csname: bool,
    /// Token lists for marks.
    ///
    /// §414
    pub cur_mark: Box<[i32]>,
    /// Governs the acceptance of `\par`.
    ///
    /// §419
    pub long_state: i32,
    /// Arguments supplied to a macro.
    ///
    /// §420
    pub pstack: Box<[i32]>,
    /// Value returned by numeric scanners.
    ///
    /// §442
    pub cur_val: i32,
    /// The “level” of this value.
    ///
    /// §442
    pub cur_val_level: i32,
    /// `scan_int` sets this to 8, 10, 16, or zero.
    ///
    /// §470
    pub radix: i32,
    /// Order of infinity found by `scan_dimen`.
    ///
    /// §479
    pub cur_order: i32,
    /// Used for `\read`.
    ///
    /// §512
    pub read_file: Box<[TextFile]>,
    /// State of `read_file[n]`.
    ///
    /// §512
    pub read_open: Box<[u8]>,
    /// Top of the condition stack.
    ///
    /// §521
    pub cond_ptr: i32,
    /// Upper bound on `fi_or_else` codes.
    ///
    /// §521
    pub if_limit: i32,
    /// Type of conditional being worked on.
    ///
    /// §521
    pub cur_if: i32,
    /// Line where that conditional began.
    ///
    /// §521
    pub if_line: i32,
    /// Skipping began here.
    ///
    /// §525
    pub skip_line: i32,
    /// Name of file just scanned.
    ///
    /// §544
    pub cur_name: i32,
    /// File area just scanned, or `""`.
    ///
    /// §544
    pub cur_area: i32,
    /// File extension just scanned, or `""`.
    ///
    /// §544
    pub cur_ext: i32,
    /// The most recent ‘`/`’, if any.
    ///
    /// §545
    pub area_delimiter: i32,
    /// The most recent ‘`.`’, if any.
    ///
    /// §545
    pub ext_delimiter: i32,
    /// Are we between quotes?
    ///
    /// §545
    pub quoted_filename: bool,
    /// Does a space end the name?
    ///
    /// §545
    pub stop_at_space: bool,
    /// §552
    pub tex_format_default: Box<[u8]>,
    /// Is a file name being scanned?
    ///
    /// §559
    pub name_in_progress: bool,
    /// Principal file name.
    ///
    /// §559
    pub job_name: i32,
    /// Has the transcript file been opened?
    ///
    /// §559
    pub log_opened: bool,
    /// The device-independent output goes here.
    ///
    /// §564
    pub dvi_file: PascalFile<u8>,
    /// Full name of the output file.
    ///
    /// §564
    pub output_file_name: i32,
    /// Full name of the log file.
    ///
    /// §564
    pub log_name: i32,
    /// §571
    pub tfm_file: PascalFile<u8>,
    /// The big collection of font data.
    ///
    /// §581
    pub font_info: Box<[MemoryWord]>,
    /// First unused word of `font_info`.
    ///
    /// §581
    pub fmem_ptr: i32,
    /// Largest internal font number in use.
    ///
    /// §581
    pub font_ptr: i32,
    /// Check sum.
    ///
    /// §581
    pub font_check: Box<[FourQuarters]>,
    /// “at” size.
    ///
    /// §581
    pub font_size: Box<[i32]>,
    /// “design” size.
    ///
    /// §581
    pub font_dsize: Box<[i32]>,
    /// How many font parameters are present.
    ///
    /// §581
    pub font_params: Box<[i32]>,
    /// Name of the font.
    ///
    /// §581
    pub font_name: Box<[i32]>,
    /// Area of the font.
    ///
    /// §581
    pub font_area: Box<[i32]>,
    /// Beginning (smallest) character code.
    ///
    /// §581
    pub font_bc: Box<[u8]>,
    /// Ending (largest) character code.
    ///
    /// §581
    pub font_ec: Box<[u8]>,
    /// Glue specification for interword space, `null` if not allocated.
    ///
    /// §581
    pub font_glue: Box<[i32]>,
    /// Has a character from this font actually appeared in the output?
    ///
    /// §581
    pub font_used: Box<[bool]>,
    /// Current `\hyphenchar` values.
    ///
    /// §581
    pub hyphen_char: Box<[i32]>,
    /// Current `\skewchar` values.
    ///
    /// §581
    pub skew_char: Box<[i32]>,
    /// Start of `lig_kern` program for left boundary character, `non_address` if there is none.
    ///
    /// §581
    pub bchar_label: Box<[i32]>,
    /// Boundary character, `non_char` if there is none.
    ///
    /// §581
    pub font_bchar: Box<[u16]>,
    /// `font_bchar` if it doesn’t exist in the font, otherwise `non_char`.
    ///
    /// §581
    pub font_false_bchar: Box<[u16]>,
    /// Base addresses for `char_info`.
    ///
    /// §582
    pub char_base: Box<[i32]>,
    /// Base addresses for widths.
    ///
    /// §582
    pub width_base: Box<[i32]>,
    /// Base addresses for heights.
    ///
    /// §582
    pub height_base: Box<[i32]>,
    /// Base addresses for depths.
    ///
    /// §582
    pub depth_base: Box<[i32]>,
    /// Base addresses for italic corrections.
    ///
    /// §582
    pub italic_base: Box<[i32]>,
    /// Base addresses for ligature/kerning programs.
    ///
    /// §582
    pub lig_kern_base: Box<[i32]>,
    /// Base addresses for kerns.
    ///
    /// §582
    pub kern_base: Box<[i32]>,
    /// Base addresses for extensible recipes.
    ///
    /// §582
    pub exten_base: Box<[i32]>,
    /// Base addresses for font parameters.
    ///
    /// §582
    pub param_base: Box<[i32]>,
    /// Nonexistent character information.
    ///
    /// §587
    pub null_character: FourQuarters,
    /// The number of pages that have been shipped out.
    ///
    /// §625
    pub total_pages: i32,
    /// Maximum height-plus-depth of pages shipped so far.
    ///
    /// §625
    pub max_v: i32,
    /// Maximum width of pages shipped so far.
    ///
    /// §625
    pub max_h: i32,
    /// Deepest nesting of `push` commands encountered so far.
    ///
    /// §625
    pub max_push: i32,
    /// Location of previous `bop` in the `DVI` output.
    ///
    /// §625
    pub last_bop: i32,
    /// Recent outputs that didn’t ship anything out.
    ///
    /// §625
    pub dead_cycles: i32,
    /// Are we inside a leader box?
    ///
    /// §625
    pub doing_leaders: bool,
    /// Character and font in current `char_node`.
    ///
    /// §625
    pub c: i32,
    /// Character and font in current `char_node`.
    ///
    /// §625
    pub f: i32,
    /// Size of current rule being output.
    ///
    /// §625
    pub rule_ht: i32,
    /// Size of current rule being output.
    ///
    /// §625
    pub rule_dp: i32,
    /// Size of current rule being output.
    ///
    /// §625
    pub rule_wd: i32,
    /// Current glue specification.
    ///
    /// §625
    pub g: i32,
    /// Quantities used in calculations for leaders.
    ///
    /// §625
    pub lq: i32,
    /// Quantities used in calculations for leaders.
    ///
    /// §625
    pub lr: i32,
    /// Buffer for `DVI` output.
    ///
    /// §628
    pub dvi_buf: Box<[u8]>,
    /// Half of `dvi_buf_size`.
    ///
    /// §628
    pub half_buf: i32,
    /// End of the current half buffer.
    ///
    /// §628
    pub dvi_limit: i32,
    /// The next available buffer address.
    ///
    /// §628
    pub dvi_ptr: i32,
    /// `dvi_buf_size` times the number of times the output buffer has been fully emptied.
    ///
    /// §628
    pub dvi_offset: i32,
    /// The number of bytes already output to `dvi_file`.
    ///
    /// §628
    pub dvi_gone: i32,
    /// Heads of the down and right stacks.
    ///
    /// §638
    pub down_ptr: i32,
    /// Heads of the down and right stacks.
    ///
    /// §638
    pub right_ptr: i32,
    /// A `DVI` reader program thinks we are here.
    ///
    /// §649
    pub dvi_h: i32,
    /// A `DVI` reader program thinks we are here.
    ///
    /// §649
    pub dvi_v: i32,
    /// TeX thinks we are here.
    ///
    /// §649
    pub cur_h: i32,
    /// TeX thinks we are here.
    ///
    /// §649
    pub cur_v: i32,
    /// The current font.
    ///
    /// §649
    pub dvi_f: i32,
    /// Current depth of output box nesting, initially `-1`.
    ///
    /// §649
    pub cur_s: i32,
    /// §682
    pub pdf_mem_size: i32,
    /// §682
    pub pdf_mem: Box<[i32]>,
    /// §682
    pub pdf_mem_ptr: i32,
    /// The PDF output file.
    ///
    /// §687
    pub pdf_file: PascalFile<u8>,
    /// Pointer to the PDF output buffer or PDF object stream buffer.
    ///
    /// §687
    pub pdf_buf: usize,
    /// End of PDF output buffer or PDF object stream buffer.
    ///
    /// §687
    pub pdf_buf_size: i32,
    /// Pointer to the first unused byte in the PDF buffer or object stream buffer.
    ///
    /// §687
    pub pdf_ptr: i32,
    /// The PDF output buffer.
    ///
    /// §687
    pub pdf_op_buf: Box<[u8]>,
    /// The PDF object stream buffer.
    ///
    /// §687
    pub pdf_os_buf: Box<[u8]>,
    /// Current size of the PDF object stream buffer, grows dynamically.
    ///
    /// §687
    pub pdf_os_buf_size: i32,
    /// Array of object numbers within object stream.
    ///
    /// §687
    pub pdf_os_objnum: Box<[i32]>,
    /// Array of object offsets within object stream.
    ///
    /// §687
    pub pdf_os_objoff: Box<[i32]>,
    /// Pointer into `pdf_os_objnum` and `pdf_os_objoff`.
    ///
    /// §687
    pub pdf_os_objidx: i32,
    /// Counter for object stream objects.
    ///
    /// §687
    pub pdf_os_cntr: i32,
    /// Store for PDF buffer `pdf_ptr` while inside object streams.
    ///
    /// §687
    pub pdf_op_ptr: i32,
    /// Store for object stream `pdf_ptr` while outside object streams.
    ///
    /// §687
    pub pdf_os_ptr: i32,
    /// True if producing object stream.
    ///
    /// §687
    pub pdf_os_mode: bool,
    /// True if object streams are globally enabled.
    ///
    /// §687
    pub pdf_os_enable: bool,
    /// Number of current object stream object.
    ///
    /// §687
    pub pdf_os_cur_objnum: i32,
    /// Number of bytes that were flushed to output.
    ///
    /// §687
    pub pdf_gone: i32,
    /// To save `pdf_offset`.
    ///
    /// §687
    pub pdf_save_offset: i32,
    /// Which state of compression we are in.
    ///
    /// §687
    pub zip_write_state: i32,
    /// Fixed major part of the PDF version.
    ///
    /// §687
    pub fixed_pdf_major_version: i32,
    /// Fixed minor part of the PDF version.
    ///
    /// §687
    pub fixed_pdf_minor_version: i32,
    /// Fixed level for activating PDF object streams.
    ///
    /// §687
    pub fixed_pdf_objcompresslevel: i32,
    /// Flag if the PDF version has been written.
    ///
    /// §687
    pub pdf_version_written: bool,
    /// Fixed output format.
    ///
    /// §687
    pub fixed_pdfoutput: i32,
    /// `fixed_pdfoutput` has been set?
    ///
    /// §687
    pub fixed_pdfoutput_set: bool,
    /// §687
    pub fixed_gamma: i32,
    /// §687
    pub fixed_image_gamma: i32,
    /// §687
    pub fixed_image_hicolor: bool,
    /// §687
    pub fixed_image_apply_gamma: i32,
    /// §687
    pub epochseconds: i32,
    /// §687
    pub microseconds: i32,
    /// `fixed \\pdfdraftmode`.
    ///
    /// §687
    pub fixed_pdf_draftmode: i32,
    /// `fixed_pdf_draftmode` has been set?
    ///
    /// §687
    pub fixed_pdf_draftmode_set: bool,
    /// §687
    pub pdf_page_group_val: i32,
    /// Scaled value corresponds to 1bp.
    ///
    /// §694
    pub one_bp: i32,
    /// Scaled value corresponds to 100bp.
    ///
    /// §694
    pub one_hundred_bp: i32,
    /// Scaled value corresponds to 100in.
    ///
    /// §694
    pub one_hundred_inch: i32,
    /// (1in in sp)/`maxdimen`.
    ///
    /// §694
    pub one_inch: i32,
    /// `10^0..10^9`.
    ///
    /// §694
    pub ten_pow: Box<[i32]>,
    /// Amount of `scaled` that was taken out in `divide_scaled`.
    ///
    /// §694
    pub scaled_out: i32,
    /// §694
    pub init_pdf_output: bool,
    /// To save result of calculation done in `adv_char_width`.
    ///
    /// §694
    pub adv_char_width_s: i32,
    /// §694
    pub adv_char_width_s_out: i32,
    /// The current font in PDF output page.
    ///
    /// §698
    pub pdf_f: i32,
    /// Current horizontal coordinate in PDF output page.
    ///
    /// §698
    pub pdf_h: i32,
    /// Current vertical coordinate in PDF output page.
    ///
    /// §698
    pub pdf_v: i32,
    /// Horizontal coordinate in PDF output page just before `TJ` array start.
    ///
    /// §698
    pub pdf_tj_start_h: i32,
    /// Horizontal `cur_h` offset from `pdf_tj_start_h`.
    ///
    /// §698
    pub cur_delta_h: i32,
    /// Horizontal offset from `pdf_tj_start_h`.
    ///
    /// §698
    pub pdf_delta_h: i32,
    /// Current horizontal origin in PDF output page.
    ///
    /// §698
    pub pdf_origin_h: i32,
    /// Current vertical origin in PDF output page.
    ///
    /// §698
    pub pdf_origin_v: i32,
    /// We are writing string to PDF file?
    ///
    /// §698
    pub pdf_doing_string: bool,
    /// We are writing text section to PDF file?
    ///
    /// §698
    pub pdf_doing_text: bool,
    /// §698
    pub min_bp_val: i32,
    /// (TJ array system).
    ///
    /// §698
    pub min_font_val: i32,
    /// §698
    pub fixed_pk_resolution: i32,
    /// §698
    pub fixed_decimal_digits: i32,
    /// §698
    pub fixed_gen_tounicode: i32,
    /// §698
    pub fixed_inclusion_copy_font: i32,
    /// §698
    pub pk_scale_factor: i32,
    /// §698
    pub pdf_output_option: i32,
    /// §698
    pub pdf_output_value: i32,
    /// §698
    pub pdf_draftmode_option: i32,
    /// §698
    pub pdf_draftmode_value: i32,
    /// `a` value of the current text matrix, i.e., the current horizontal scaling factor.
    ///
    /// §698
    pub pdf_cur_tm_a: i32,
    /// Last font in PDF output page; this can differ from `pdf_f`.
    ///
    /// §698
    pub pdf_last_f: i32,
    /// Last font size in PDF output page.
    ///
    /// §698
    pub pdf_last_fs: i32,
    /// Font used to insert artificial interword spaces.
    ///
    /// §698
    pub pdf_dummy_font: i32,
    /// §703
    pub obj_tab_size: i32,
    /// §703
    pub obj_tab: Box<[ObjEntry]>,
    /// §703
    pub head_tab: Box<[i32]>,
    /// §703
    pub pages_tail: i32,
    /// User objects counter.
    ///
    /// §703
    pub obj_ptr: i32,
    /// System objects counter, including object streams.
    ///
    /// §703
    pub sys_obj_ptr: i32,
    /// Pointer to most recently generated pages object.
    ///
    /// §703
    pub pdf_last_pages: i32,
    /// Pointer to most recently generated page object.
    ///
    /// §703
    pub pdf_last_page: i32,
    /// Pointer to most recently generated stream.
    ///
    /// §703
    pub pdf_last_stream: i32,
    /// Length of most recently generated stream.
    ///
    /// §703
    pub pdf_stream_length: i32,
    /// File offset of the last stream length.
    ///
    /// §703
    pub pdf_stream_length_offset: i32,
    /// Flag whether to seek back and write `/Length`.
    ///
    /// §703
    pub pdf_seek_write_length: bool,
    /// Byte most recently written to PDF file; for `endstream` in new line.
    ///
    /// §703
    pub pdf_last_byte: i32,
    /// For use with `pdf_append_list`.
    ///
    /// §703
    pub pdf_append_list_arg: i32,
    /// For use with `set_ff`.
    ///
    /// §703
    pub ff: i32,
    /// §703
    pub pdf_box_spec_media: i32,
    /// §703
    pub pdf_box_spec_crop: i32,
    /// §703
    pub pdf_box_spec_bleed: i32,
    /// §703
    pub pdf_box_spec_trim: i32,
    /// §703
    pub pdf_box_spec_art: i32,
    /// Collection of image types used in current page/form.
    ///
    /// §708
    pub pdf_image_procset: i32,
    /// Mask of used ProcSet’s in the current page/form.
    ///
    /// §708
    pub pdf_text_procset: bool,
    /// The type of font.
    ///
    /// §711
    pub pdf_font_type: Box<[u8]>,
    /// Pointer to additional attributes.
    ///
    /// §711
    pub pdf_font_attr: Box<[i32]>,
    /// Disable generating ToUnicode for this font?
    ///
    /// §711
    pub pdf_font_nobuiltin_tounicode: Box<[bool]>,
    /// To mark used chars.
    ///
    /// §715
    pub pdf_char_used: Box<[[u8; 32]]>,
    /// Used size of font in PDF file.
    ///
    /// §715
    pub pdf_font_size: Box<[i32]>,
    /// Mapping between internal font number in TeX and font name defined in resources in PDF file.
    ///
    /// §715
    pub pdf_font_num: Box<[i32]>,
    /// Pointer into AVL tree of font mappings.
    ///
    /// §715
    pub pdf_font_map: Box<[i32]>,
    /// List of used fonts in current page.
    ///
    /// §715
    pub pdf_font_list: i32,
    /// Global prefix of resources name.
    ///
    /// §715
    pub pdf_resname_prefix: i32,
    /// The number of the most recently string created by `tokens_to_string`.
    ///
    /// §715
    pub last_tokens_string: i32,
    /// Base addresses of character packets from virtual fonts.
    ///
    /// §717
    pub vf_packet_base: Box<[i32]>,
    /// Default font in a `VF` file.
    ///
    /// §717
    pub vf_default_font: Box<[u16]>,
    /// Number of local fonts in a `VF` file.
    ///
    /// §717
    pub vf_local_font_num: Box<[u16]>,
    /// Length of the current packet.
    ///
    /// §717
    pub vf_packet_length: i32,
    /// §717
    pub vf_file: PascalFile<u8>,
    /// The local fonts counter.
    ///
    /// §717
    pub vf_nf: i32,
    /// External font numbers.
    ///
    /// §717
    pub vf_e_fnts: Box<[i32]>,
    /// Corresponding internal font numbers.
    ///
    /// §717
    pub vf_i_fnts: Box<[u16]>,
    /// Accumulator.
    ///
    /// §717
    pub tmp_w: MemoryWord,
    /// Current recursion level.
    ///
    /// §730
    pub vf_cur_s: i32,
    /// §730
    pub vf_stack: Box<[VfStackRecord]>,
    /// Pointer into `vf_stack`.
    ///
    /// §730
    pub vf_stack_ptr: i32,
    /// §781
    pub saved_pdf_cur_form: i32,
    /// The complete banner.
    ///
    /// §818
    pub pdftex_banner: i32,
    /// Glue found by `hpack` or `vpack`.
    ///
    /// §825
    pub total_stretch: Box<[i32]>,
    /// Glue found by `hpack` or `vpack`.
    ///
    /// §825
    pub total_shrink: Box<[i32]>,
    /// Badness of the most recently packaged box.
    ///
    /// §825
    pub last_badness: i32,
    /// Tail of adjustment list.
    ///
    /// §826
    pub adjust_tail: i32,
    /// Link to base font (used for expanded fonts only).
    ///
    /// §828
    pub pdf_font_blink: Box<[u16]>,
    /// Link to expanded fonts (used for base fonts only).
    ///
    /// §828
    pub pdf_font_elink: Box<[u16]>,
    /// Has font a real space char?
    ///
    /// §828
    pub pdf_font_has_space_char: Box<[bool]>,
    /// Link to font expanded by stretch limi.
    ///
    /// §828
    pub pdf_font_stretch: Box<[i32]>,
    /// Link to font expanded by shrink limit.
    ///
    /// §828
    pub pdf_font_shrink: Box<[i32]>,
    /// Amount of one step of expansion.
    ///
    /// §828
    pub pdf_font_step: Box<[i32]>,
    /// Expansion ratio of a particular font.
    ///
    /// §828
    pub pdf_font_expand_ratio: Box<[i32]>,
    /// This font is auto-expanded?
    ///
    /// §828
    pub pdf_font_auto_expand: Box<[bool]>,
    /// Base of left-protruding factor.
    ///
    /// §828
    pub pdf_font_lp_base: Box<[i32]>,
    /// Base of right-protruding factor.
    ///
    /// §828
    pub pdf_font_rp_base: Box<[i32]>,
    /// Base of font expansion factor.
    ///
    /// §828
    pub pdf_font_ef_base: Box<[i32]>,
    /// Base of kern before space.
    ///
    /// §828
    pub pdf_font_kn_bs_base: Box<[i32]>,
    /// Base of stretch before space.
    ///
    /// §828
    pub pdf_font_st_bs_base: Box<[i32]>,
    /// Base of shrink before space.
    ///
    /// §828
    pub pdf_font_sh_bs_base: Box<[i32]>,
    /// Base of kern before character.
    ///
    /// §828
    pub pdf_font_kn_bc_base: Box<[i32]>,
    /// Base of kern after character.
    ///
    /// §828
    pub pdf_font_kn_ac_base: Box<[i32]>,
    /// Current expansion ratio.
    ///
    /// §828
    pub font_expand_ratio: i32,
    /// §828
    pub last_leftmost_char: i32,
    /// §828
    pub last_rightmost_char: i32,
    /// Stack for `find_protchar_left()` and `find_protchar_right()`.
    ///
    /// §828
    pub hlist_stack: Box<[i32]>,
    /// Fill level for `hlist_stack`.
    ///
    /// §828
    pub hlist_stack_level: i32,
    /// §836
    pub pre_adjust_tail: i32,
    /// Source file line where the current paragraph or alignment began; a negative value denotes alignment.
    ///
    /// §844
    pub pack_begin_line: i32,
    /// §867
    pub empty_field: TwoHalves,
    /// §867
    pub null_delimiter: FourQuarters,
    /// Beginning of mlist to be translated.
    ///
    /// §902
    pub cur_mlist: i32,
    /// Style code at current place in the list.
    ///
    /// §902
    pub cur_style: i32,
    /// Size code corresponding to `cur_style`.
    ///
    /// §902
    pub cur_size: i32,
    /// The math unit width corresponding to `cur_size`.
    ///
    /// §902
    pub cur_mu: i32,
    /// Should `mlist_to_hlist` insert penalties?
    ///
    /// §902
    pub mlist_penalties: bool,
    /// The `font` field of a `math_char`.
    ///
    /// §907
    pub cur_f: i32,
    /// The `character` field of a `math_char`.
    ///
    /// §907
    pub cur_c: i32,
    /// The `char_info` of a `math_char`, or a lig/kern instruction.
    ///
    /// §907
    pub cur_i: FourQuarters,
    /// Used to find inter-element spacing.
    ///
    /// §947
    pub magic_offset: i32,
    /// Current position in preamble list.
    ///
    /// §953
    pub cur_align: i32,
    /// Start of currently spanned columns in preamble list.
    ///
    /// §953
    pub cur_span: i32,
    /// Place to copy when extending a periodic preamble.
    ///
    /// §953
    pub cur_loop: i32,
    /// Most recently pushed-down alignment stack node.
    ///
    /// §953
    pub align_ptr: i32,
    /// Adjustment list pointers.
    ///
    /// §953
    pub cur_head: i32,
    /// Adjustment list pointers.
    ///
    /// §953
    pub cur_tail: i32,
    /// Pre-adjustment list pointers.
    ///
    /// §953
    pub cur_pre_head: i32,
    /// Pre-adjustment list pointers.
    ///
    /// §953
    pub cur_pre_tail: i32,
    /// The `hlist_node` for the last line of the new paragraph.
    ///
    /// §997
    pub just_box: i32,
    /// Most recent node on passive list.
    ///
    /// §1004
    pub passive: i32,
    /// Most recent node that has been printed.
    ///
    /// §1004
    pub printed_node: i32,
    /// The number of passive nodes allocated on this pass.
    ///
    /// §1004
    pub pass_number: i32,
    /// Distance from first active node to `cur_p`.
    ///
    /// §1006
    pub active_width: Box<[i32]>,
    /// Distance from current active node.
    ///
    /// §1006
    pub cur_active_width: Box<[i32]>,
    /// Length of an “empty” line.
    ///
    /// §1006
    pub background: Box<[i32]>,
    /// Length being computed after current break.
    ///
    /// §1006
    pub break_width: Box<[i32]>,
    /// Make `auto_breaking` accessible out of `line_break`.
    ///
    /// §1006
    pub auto_breaking: bool,
    /// Make `prev_p` accessible out of `line_break`.
    ///
    /// §1006
    pub prev_p: i32,
    /// To access the first node of the paragraph.
    ///
    /// §1006
    pub first_p: i32,
    /// Pointer to the previous char of an implicit kern.
    ///
    /// §1006
    pub prev_char_p: i32,
    /// Pointer to the next char of an implicit kern.
    ///
    /// §1006
    pub next_char_p: i32,
    /// Force break at the previous legal breakpoint?
    ///
    /// §1006
    pub try_prev_break: bool,
    /// The previous legal breakpoint.
    ///
    /// §1006
    pub prev_legal: i32,
    /// To save `prev_p` corresponding to `prev_legal`.
    ///
    /// §1006
    pub prev_prev_legal: i32,
    /// To save `auto_breaking` corresponding to `prev_legal`.
    ///
    /// §1006
    pub prev_auto_breaking: bool,
    /// To save `active_width` corresponding to `prev_legal`.
    ///
    /// §1006
    pub prev_active_width: Box<[i32]>,
    /// The last `cur_p` that has been rejected.
    ///
    /// §1006
    pub rejected_cur_p: i32,
    /// `cur_p` is still before `rejected_cur_p`?
    ///
    /// §1006
    pub before_rejected_cur_p: bool,
    /// Maximal stretch ratio of expanded fonts.
    ///
    /// §1006
    pub max_stretch_ratio: i32,
    /// Maximal shrink ratio of expanded fonts.
    ///
    /// §1006
    pub max_shrink_ratio: i32,
    /// The current step of expanded fonts.
    ///
    /// §1006
    pub cur_font_step: i32,
    /// Have we complained about infinite shrinkage?
    ///
    /// §1008
    pub no_shrink_error_yet: bool,
    /// The current breakpoint under consideration.
    ///
    /// §1011
    pub cur_p: i32,
    /// Is this our second attempt to break this paragraph?
    ///
    /// §1011
    pub second_pass: bool,
    /// Is this our final attempt to break this paragraph?
    ///
    /// §1011
    pub final_pass: bool,
    /// Maximum badness on feasible lines.
    ///
    /// §1011
    pub threshold: i32,
    /// Best total demerits known for current line class and position, given the fitness.
    ///
    /// §1016
    pub minimal_demerits: Box<[i32]>,
    /// Best total demerits known for current line class and position.
    ///
    /// §1016
    pub minimum_demerits: i32,
    /// How to achieve `minimal_demerits`.
    ///
    /// §1016
    pub best_place: Box<[i32]>,
    /// Corresponding line number.
    ///
    /// §1016
    pub best_pl_line: Box<[i32]>,
    /// The length of discretionary material preceding a break.
    ///
    /// §1022
    pub disc_width: Box<[i32]>,
    /// Line numbers `>easy_line` are equivalent in break nodes.
    ///
    /// §1030
    pub easy_line: i32,
    /// Line numbers `>last_special_line` all have the same width.
    ///
    /// §1030
    pub last_special_line: i32,
    /// The width of all lines `<=last_special_line`, if no `\parshape` has been specified.
    ///
    /// §1030
    pub first_width: i32,
    /// The width of all lines `>last_special_line`.
    ///
    /// §1030
    pub second_width: i32,
    /// Left margin to go with `first_width`.
    ///
    /// §1030
    pub first_indent: i32,
    /// Left margin to go with `second_width`.
    ///
    /// §1030
    pub second_indent: i32,
    /// Use this passive node and its predecessors.
    ///
    /// §1055
    pub best_bet: i32,
    /// The demerits associated with `best_bet`.
    ///
    /// §1055
    pub fewest_demerits: i32,
    /// Line number following the last line of the new paragraph.
    ///
    /// §1055
    pub best_line: i32,
    /// The difference between `line_number(best_bet)` and the optimum `best_line`.
    ///
    /// §1055
    pub actual_looseness: i32,
    /// The difference between the current line number and the optimum `best_line`.
    ///
    /// §1055
    pub line_diff: i32,
    /// Word to be hyphenated.
    ///
    /// §1076
    pub hc: Box<[u16]>,
    /// The number of positions occupied in `hc`; not always a `small_number`.
    ///
    /// §1076
    pub hn: i32,
    /// Nodes `ha..hb` should be replaced by the hyphenated result.
    ///
    /// §1076
    pub ha: i32,
    /// Nodes `ha..hb` should be replaced by the hyphenated result.
    ///
    /// §1076
    pub hb: i32,
    /// Font number of the letters in `hc`.
    ///
    /// §1076
    pub hf: i32,
    /// Like `hc`, before conversion to lowercase.
    ///
    /// §1076
    pub hu: Box<[u16]>,
    /// Hyphen character of the relevant font.
    ///
    /// §1076
    pub hyf_char: i32,
    /// Current hyphenation table of interest.
    ///
    /// §1076
    pub cur_lang: i32,
    /// Current hyphenation table of interest.
    ///
    /// §1076
    pub init_cur_lang: i32,
    /// Limits on fragment sizes.
    ///
    /// §1076
    pub l_hyf: i32,
    /// Limits on fragment sizes.
    ///
    /// §1076
    pub r_hyf: i32,
    /// Limits on fragment sizes.
    ///
    /// §1076
    pub init_l_hyf: i32,
    /// Limits on fragment sizes.
    ///
    /// §1076
    pub init_r_hyf: i32,
    /// Boundary character after `c_n`.
    ///
    /// §1076
    pub hyf_bchar: i32,
    /// Odd values indicate discretionary hyphens.
    ///
    /// §1084
    pub hyf: Box<[u8]>,
    /// List of punctuation characters preceding the word.
    ///
    /// §1084
    pub init_list: i32,
    /// Does `init_list` represent a ligature?
    ///
    /// §1084
    pub init_lig: bool,
    /// If so, did the ligature involve a left boundary?
    ///
    /// §1084
    pub init_lft: bool,
    /// First hyphen in a ligature, if any.
    ///
    /// §1089
    pub hyphen_passed: i32,
    /// Characters before and after the cursor.
    ///
    /// §1091
    pub cur_l: i32,
    /// Characters before and after the cursor.
    ///
    /// §1091
    pub cur_r: i32,
    /// Where a ligature should be detached.
    ///
    /// §1091
    pub cur_q: i32,
    /// Unfinished business to the right of the cursor.
    ///
    /// §1091
    pub lig_stack: i32,
    /// Should a ligature node be made for `cur_l`?
    ///
    /// §1091
    pub ligature_present: bool,
    /// Did we hit a ligature with a boundary character?
    ///
    /// §1091
    pub lft_hit: bool,
    /// Did we hit a ligature with a boundary character?
    ///
    /// §1091
    pub rt_hit: bool,
    /// `trie_link`, `trie_char`, `trie_op`.
    ///
    /// §1105
    pub trie: Box<[TwoHalves]>,
    /// Position `k-j` of `n_j`.
    ///
    /// §1105
    pub hyf_distance: Box<[u8]>,
    /// Value of `n_j`.
    ///
    /// §1105
    pub hyf_num: Box<[u8]>,
    /// Continuation code.
    ///
    /// §1105
    pub hyf_next: Box<[u16]>,
    /// Offset for current language.
    ///
    /// §1105
    pub op_start: Box<[u16]>,
    /// Exception words.
    ///
    /// §1110
    pub hyph_word: Box<[i32]>,
    /// Lists of hyphen positions.
    ///
    /// §1110
    pub hyph_list: Box<[i32]>,
    /// The number of words in the exception dictionary.
    ///
    /// §1110
    pub hyph_count: i32,
    /// Trie op codes for quadruples.
    ///
    /// §1127
    pub trie_op_hash: Box<[u16]>,
    /// Largest opcode used so far for this language.
    ///
    /// §1127
    pub trie_used: Box<[u16]>,
    /// Language part of a hashed quadruple.
    ///
    /// §1127
    pub trie_op_lang: Box<[u8]>,
    /// Opcode corresponding to a hashed quadruple.
    ///
    /// §1127
    pub trie_op_val: Box<[u16]>,
    /// Number of stored ops so far.
    ///
    /// §1127
    pub trie_op_ptr: i32,
    /// Characters to match.
    ///
    /// §1131
    pub trie_c: Box<[u8]>,
    /// Operations to perform.
    ///
    /// §1131
    pub trie_o: Box<[u16]>,
    /// Left subtrie links.
    ///
    /// §1131
    pub trie_l: Box<[i32]>,
    /// Right subtrie links.
    ///
    /// §1131
    pub trie_r: Box<[i32]>,
    /// The number of nodes in the trie.
    ///
    /// §1131
    pub trie_ptr: i32,
    /// Used to identify equivalent subtries.
    ///
    /// §1131
    pub trie_hash: Box<[i32]>,
    /// Does a family start here?
    ///
    /// §1134
    pub trie_taken: Box<[bool]>,
    /// The first possible slot for each character.
    ///
    /// §1134
    pub trie_min: Box<[i32]>,
    /// Largest location used in `trie`.
    ///
    /// §1134
    pub trie_max: i32,
    /// Is the trie still in linked form?
    ///
    /// §1134
    pub trie_not_ready: bool,
    /// Height of the best box, without stretching or shrinking.
    ///
    /// §1155
    pub best_height_plus_depth: i32,
    /// The final node on the current page.
    ///
    /// §1164
    pub page_tail: i32,
    /// What is on the current page so far?
    ///
    /// §1164
    pub page_contents: i32,
    /// Maximum box depth on page being built.
    ///
    /// §1164
    pub page_max_depth: i32,
    /// Break here to get the best page known so far.
    ///
    /// §1164
    pub best_page_break: i32,
    /// The score for this currently best page.
    ///
    /// §1164
    pub least_page_cost: i32,
    /// Its `page_goal`.
    ///
    /// §1164
    pub best_size: i32,
    /// Height and glue of the current page.
    ///
    /// §1166
    pub page_so_far: Box<[i32]>,
    /// Used to implement `\lastskip`.
    ///
    /// §1166
    pub last_glue: i32,
    /// Used to implement `\lastpenalty`.
    ///
    /// §1166
    pub last_penalty: i32,
    /// Used to implement `\lastkern`.
    ///
    /// §1166
    pub last_kern: i32,
    /// Used to implement `\lastnodetype`.
    ///
    /// §1166
    pub last_node_type: i32,
    /// Sum of the penalties for insertions that were held over.
    ///
    /// §1166
    pub insert_penalties: i32,
    /// Are we in the midst of an output routine?
    ///
    /// §1173
    pub output_active: bool,
    /// The current font.
    ///
    /// §1216
    pub main_f: i32,
    /// Character information bytes for `cur_l`.
    ///
    /// §1216
    pub main_i: FourQuarters,
    /// Ligature/kern command.
    ///
    /// §1216
    pub main_j: FourQuarters,
    /// Index into `font_info`.
    ///
    /// §1216
    pub main_k: i32,
    /// Temporary register for list manipulation.
    ///
    /// §1216
    pub main_p: i32,
    /// Space factor value.
    ///
    /// §1216
    pub main_s: i32,
    /// Boundary character of current font, or `non_char`.
    ///
    /// §1216
    pub bchar: i32,
    /// Nonexistent character matching `bchar`, or `non_char`.
    ///
    /// §1216
    pub false_bchar: i32,
    /// Should the left boundary be ignored?
    ///
    /// §1216
    pub cancel_boundary: bool,
    /// Should we insert a discretionary node?
    ///
    /// §1216
    pub ins_disc: bool,
    /// Box to be placed into its context.
    ///
    /// §1259
    pub cur_box: i32,
    /// Zero, or a saved token.
    ///
    /// §1451
    pub after_token: i32,
    /// Has the long `\errmessage` help been used?
    ///
    /// §1466
    pub long_help_seen: bool,
    /// §1484
    pub format_ident: i32,
    /// For input or output of format information.
    ///
    /// §1490
    pub fmt_file: PascalFile<MemoryWord>,
    /// A sacrifice of purity for economy.
    ///
    /// §1518
    pub ready_already: i32,
    /// §1529
    pub write_file: Box<[TextFile]>,
    /// §1529
    pub write_open: Box<[bool]>,
    /// `eqtb` address of `\write`.
    ///
    /// §1532
    pub write_loc: i32,
    /// §1550
    pub pdf_last_obj: i32,
    /// §1554
    pub pdf_last_xform: i32,
    /// §1557
    pub pdf_last_ximage: i32,
    /// §1557
    pub pdf_last_ximage_pages: i32,
    /// §1557
    pub pdf_last_ximage_colordepth: i32,
    /// §1557
    pub alt_rule: i32,
    /// §1557
    pub warn_pdfpagebox: bool,
    /// §1564
    pub pdf_last_annot: i32,
    /// §1566
    pub pdf_last_link: i32,
    /// §1577
    pub pdf_last_x_pos: i32,
    /// §1577
    pub pdf_last_y_pos: i32,
    /// §1577
    pub pdf_snapx_refpos: i32,
    /// §1577
    pub pdf_snapy_refpos: i32,
    /// §1577
    pub count_do_snapy: i32,
    /// Global multi-purpose return value.
    ///
    /// §1590
    pub pdf_retval: i32,
    /// Width of page being shipped.
    ///
    /// §1635
    pub cur_page_width: i32,
    /// Height of page being shipped.
    ///
    /// §1635
    pub cur_page_height: i32,
    /// Horizontal offset of page being shipped.
    ///
    /// §1635
    pub cur_h_offset: i32,
    /// Vertical offset of page being shipped.
    ///
    /// §1635
    pub cur_v_offset: i32,
    /// List of objects in the current page.
    ///
    /// §1635
    pub pdf_obj_list: i32,
    /// List of forms in the current page.
    ///
    /// §1635
    pub pdf_xform_list: i32,
    /// List of images in the current page.
    ///
    /// §1635
    pub pdf_ximage_list: i32,
    /// Pointer to the last thread.
    ///
    /// §1635
    pub last_thread: i32,
    /// Dimensions of the last thread.
    ///
    /// §1635
    pub pdf_thread_ht: i32,
    /// Dimensions of the last thread.
    ///
    /// §1635
    pub pdf_thread_dp: i32,
    /// Dimensions of the last thread.
    ///
    /// §1635
    pub pdf_thread_wd: i32,
    /// Identifier of the last thread.
    ///
    /// §1635
    pub pdf_last_thread_id: i32,
    /// Is identifier of the last thread named.
    ///
    /// §1635
    pub pdf_last_thread_named_id: bool,
    /// Depth of nesting of box containing the last thread.
    ///
    /// §1635
    pub pdf_thread_level: i32,
    /// List of annotations in the current page.
    ///
    /// §1635
    pub pdf_annot_list: i32,
    /// List of link annotations in the current page.
    ///
    /// §1635
    pub pdf_link_list: i32,
    /// List of destinations in the current page.
    ///
    /// §1635
    pub pdf_dest_list: i32,
    /// List of thread beads in the current page.
    ///
    /// §1635
    pub pdf_bead_list: i32,
    /// Counter of objects.
    ///
    /// §1635
    pub pdf_obj_count: i32,
    /// Counter of forms.
    ///
    /// §1635
    pub pdf_xform_count: i32,
    /// Counter of images.
    ///
    /// §1635
    pub pdf_ximage_count: i32,
    /// The form being output.
    ///
    /// §1635
    pub pdf_cur_form: i32,
    /// §1635
    pub pdf_first_outline: i32,
    /// §1635
    pub pdf_last_outline: i32,
    /// §1635
    pub pdf_parent_outline: i32,
    /// Dimension of the current form.
    ///
    /// §1635
    pub pdf_xform_width: i32,
    /// Dimension of the current form.
    ///
    /// §1635
    pub pdf_xform_height: i32,
    /// Dimension of the current form.
    ///
    /// §1635
    pub pdf_xform_depth: i32,
    /// Additional keys of Info dictionary.
    ///
    /// §1635
    pub pdf_info_toks: i32,
    /// Additional keys of Catalog dictionary.
    ///
    /// §1635
    pub pdf_catalog_toks: i32,
    /// §1635
    pub pdf_catalog_openaction: i32,
    /// Additional keys of Names dictionary.
    ///
    /// §1635
    pub pdf_names_toks: i32,
    /// First unused position in `dest_names`.
    ///
    /// §1635
    pub pdf_dest_names_ptr: i32,
    /// Maximum number of names in name tree of PDF output file.
    ///
    /// §1635
    pub dest_names_size: i32,
    /// §1635
    pub dest_names: Box<[DestNameEntry]>,
    /// PK pixel density value from `texmf.cnf`.
    ///
    /// §1635
    pub pk_dpi: i32,
    /// Origin of cropped PDF images.
    ///
    /// §1635
    pub image_orig_x: i32,
    /// Origin of cropped PDF images.
    ///
    /// §1635
    pub image_orig_y: i32,
    /// Additional keys of Trailer dictionary.
    ///
    /// §1635
    pub pdf_trailer_toks: i32,
    /// Custom Trailer ID.
    ///
    /// §1635
    pub pdf_trailer_id_toks: i32,
    /// Flag to turn on/off faked interword spaces.
    ///
    /// §1635
    pub gen_faked_interword_space: bool,
    /// Flag to turn on/off running link.
    ///
    /// §1635
    pub gen_running_link: bool,
    /// Name of font used for inter-word space in PDF output.
    ///
    /// §1635
    pub pdf_space_font_name: i32,
    /// §1640
    pub pdf_link_stack: Box<[PdfLinkStackRecord]>,
    /// §1640
    pub pdf_link_stack_ptr: i32,
    /// Set to `shipping_page` when `pdf_ship_out` starts.
    ///
    /// §1647
    pub is_shipping_page: bool,
    /// Identifies compatibility and extended mode.
    ///
    /// §1659
    pub etex_mode: i32,
    /// Has eof been seen?
    ///
    /// §1667
    pub eof_seen: Box<[bool]>,
    /// Stack of LR codes for `hpack`, `ship_out`, and `init_math`.
    ///
    /// §1712
    pub lr_ptr: i32,
    /// Counts missing begins and ends.
    ///
    /// §1712
    pub lr_problems: i32,
    /// Current text direction.
    ///
    /// §1712
    pub cur_dir: i32,
    /// Stack of pseudo files.
    ///
    /// §1757
    pub pseudo_files: i32,
    /// Initial `cur_boundary`.
    ///
    /// §1780
    pub grp_stack: Box<[i32]>,
    /// Initial `cond_ptr`.
    ///
    /// §1780
    pub if_stack: Box<[i32]>,
    /// Largest allowed register number.
    ///
    /// §1821
    pub max_reg_num: i32,
    /// First line of help message.
    ///
    /// §1821
    pub max_reg_help_line: i32,
    /// Roots of sparse arrays.
    ///
    /// §1823
    pub sa_root: Box<[i32]>,
    /// Value returned by `new_index` and `find_sa_element`.
    ///
    /// §1823
    pub cur_ptr: i32,
    /// Two `null` pointers.
    ///
    /// §1823
    pub sa_null: MemoryWord,
    /// Chain of saved sparse array entries.
    ///
    /// §1842
    pub sa_chain: i32,
    /// Group level for `sa_chain`.
    ///
    /// §1842
    pub sa_level: i32,
    /// The `par_fill_skip` glue node of the new paragraph.
    ///
    /// §1849
    pub last_line_fill: i32,
    /// Special algorithm for last line of paragraph?
    ///
    /// §1849
    pub do_last_line_fit: bool,
    /// Number of words in active nodes.
    ///
    /// §1849
    pub active_node_size: i32,
    /// Infinite stretch components of `par_fill_skip`.
    ///
    /// §1849
    pub fill_width: Box<[i32]>,
    /// `shortfall` corresponding to `minimal_demerits`.
    ///
    /// §1849
    pub best_pl_short: Box<[i32]>,
    /// Corresponding glue stretch or shrink.
    ///
    /// §1849
    pub best_pl_glue: Box<[i32]>,
    /// Root of the packed trie for `hyph_codes`.
    ///
    /// §1865
    pub hyph_start: i32,
    /// Pointer to hyphenation codes for `cur_lang`.
    ///
    /// §1865
    pub hyph_index: i32,
    /// List pointers.
    ///
    /// §1866
    pub disc_ptr: Box<[i32]>,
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
            expand_depth_count: 0,
            ok_to_interrupt: false,
            arith_error: false,
            remainder: 0,
            randoms: boxed(55),
            j_random: 0,
            random_seed: 0,
            two_to_the: boxed(31),
            spec_log: boxed(28),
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
            save_tail: 0,
            prev_tail: 0,
            old_setting: 0,
            old_selector_ignored_err: 0,
            sys_time: 0,
            sys_day: 0,
            sys_month: 0,
            sys_year: 0,
            eqtb: boxed(629922),
            xeq_level: boxed(905),
            hash: boxed(626113),
            hash_used: 0,
            no_new_control_sequence: false,
            cs_count: 0,
            prim: boxed(2101),
            prim_used: 0,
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
            is_in_csname: false,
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
            pdf_mem_size: 0,
            pdf_mem: zero(),
            pdf_mem_ptr: 0,
            pdf_file: zero(),
            pdf_buf: 0,
            pdf_buf_size: 0,
            pdf_ptr: 0,
            pdf_op_buf: zero(),
            pdf_os_buf: zero(),
            pdf_os_buf_size: 0,
            pdf_os_objnum: zero(),
            pdf_os_objoff: zero(),
            pdf_os_objidx: 0,
            pdf_os_cntr: 0,
            pdf_op_ptr: 0,
            pdf_os_ptr: 0,
            pdf_os_mode: false,
            pdf_os_enable: false,
            pdf_os_cur_objnum: 0,
            pdf_gone: 0,
            pdf_save_offset: 0,
            zip_write_state: 0,
            fixed_pdf_major_version: 0,
            fixed_pdf_minor_version: 0,
            fixed_pdf_objcompresslevel: 0,
            pdf_version_written: false,
            fixed_pdfoutput: 0,
            fixed_pdfoutput_set: false,
            fixed_gamma: 0,
            fixed_image_gamma: 0,
            fixed_image_hicolor: false,
            fixed_image_apply_gamma: 0,
            epochseconds: 0,
            microseconds: 0,
            fixed_pdf_draftmode: 0,
            fixed_pdf_draftmode_set: false,
            pdf_page_group_val: 0,
            one_bp: 0,
            one_hundred_bp: 0,
            one_hundred_inch: 0,
            one_inch: 0,
            ten_pow: boxed(10),
            scaled_out: 0,
            init_pdf_output: false,
            adv_char_width_s: 0,
            adv_char_width_s_out: 0,
            pdf_f: 0,
            pdf_h: 0,
            pdf_v: 0,
            pdf_tj_start_h: 0,
            cur_delta_h: 0,
            pdf_delta_h: 0,
            pdf_origin_h: 0,
            pdf_origin_v: 0,
            pdf_doing_string: false,
            pdf_doing_text: false,
            min_bp_val: 0,
            min_font_val: 0,
            fixed_pk_resolution: 0,
            fixed_decimal_digits: 0,
            fixed_gen_tounicode: 0,
            fixed_inclusion_copy_font: 0,
            pk_scale_factor: 0,
            pdf_output_option: 0,
            pdf_output_value: 0,
            pdf_draftmode_option: 0,
            pdf_draftmode_value: 0,
            pdf_cur_tm_a: 0,
            pdf_last_f: 0,
            pdf_last_fs: 0,
            pdf_dummy_font: 0,
            obj_tab_size: 0,
            obj_tab: zero(),
            head_tab: boxed(10),
            pages_tail: 0,
            obj_ptr: 0,
            sys_obj_ptr: 0,
            pdf_last_pages: 0,
            pdf_last_page: 0,
            pdf_last_stream: 0,
            pdf_stream_length: 0,
            pdf_stream_length_offset: 0,
            pdf_seek_write_length: false,
            pdf_last_byte: 0,
            pdf_append_list_arg: 0,
            ff: 0,
            pdf_box_spec_media: 0,
            pdf_box_spec_crop: 0,
            pdf_box_spec_bleed: 0,
            pdf_box_spec_trim: 0,
            pdf_box_spec_art: 0,
            pdf_image_procset: 0,
            pdf_text_procset: false,
            pdf_font_type: zero(),
            pdf_font_attr: zero(),
            pdf_font_nobuiltin_tounicode: zero(),
            pdf_char_used: zero(),
            pdf_font_size: zero(),
            pdf_font_num: zero(),
            pdf_font_map: zero(),
            pdf_font_list: 0,
            pdf_resname_prefix: 0,
            last_tokens_string: 0,
            vf_packet_base: zero(),
            vf_default_font: zero(),
            vf_local_font_num: zero(),
            vf_packet_length: 0,
            vf_file: zero(),
            vf_nf: 0,
            vf_e_fnts: zero(),
            vf_i_fnts: zero(),
            tmp_w: zero(),
            vf_cur_s: 0,
            vf_stack: boxed(101),
            vf_stack_ptr: 0,
            saved_pdf_cur_form: 0,
            pdftex_banner: 0,
            total_stretch: boxed(4),
            total_shrink: boxed(4),
            last_badness: 0,
            adjust_tail: 0,
            pdf_font_blink: zero(),
            pdf_font_elink: zero(),
            pdf_font_has_space_char: zero(),
            pdf_font_stretch: zero(),
            pdf_font_shrink: zero(),
            pdf_font_step: zero(),
            pdf_font_expand_ratio: zero(),
            pdf_font_auto_expand: zero(),
            pdf_font_lp_base: zero(),
            pdf_font_rp_base: zero(),
            pdf_font_ef_base: zero(),
            pdf_font_kn_bs_base: zero(),
            pdf_font_st_bs_base: zero(),
            pdf_font_sh_bs_base: zero(),
            pdf_font_kn_bc_base: zero(),
            pdf_font_kn_ac_base: zero(),
            font_expand_ratio: 0,
            last_leftmost_char: 0,
            last_rightmost_char: 0,
            hlist_stack: boxed(513),
            hlist_stack_level: 0,
            pre_adjust_tail: 0,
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
            cur_pre_head: 0,
            cur_pre_tail: 0,
            just_box: 0,
            passive: 0,
            printed_node: 0,
            pass_number: 0,
            active_width: boxed(8),
            cur_active_width: boxed(8),
            background: boxed(8),
            break_width: boxed(8),
            auto_breaking: false,
            prev_p: 0,
            first_p: 0,
            prev_char_p: 0,
            next_char_p: 0,
            try_prev_break: false,
            prev_legal: 0,
            prev_prev_legal: 0,
            prev_auto_breaking: false,
            prev_active_width: boxed(8),
            rejected_cur_p: 0,
            before_rejected_cur_p: false,
            max_stretch_ratio: 0,
            max_shrink_ratio: 0,
            cur_font_step: 0,
            no_shrink_error_yet: false,
            cur_p: 0,
            second_pass: false,
            final_pass: false,
            threshold: 0,
            minimal_demerits: boxed(4),
            minimum_demerits: 0,
            best_place: boxed(4),
            best_pl_line: boxed(4),
            disc_width: boxed(8),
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
            last_node_type: 0,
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
            pdf_last_obj: 0,
            pdf_last_xform: 0,
            pdf_last_ximage: 0,
            pdf_last_ximage_pages: 0,
            pdf_last_ximage_colordepth: 0,
            alt_rule: 0,
            warn_pdfpagebox: false,
            pdf_last_annot: 0,
            pdf_last_link: 0,
            pdf_last_x_pos: 0,
            pdf_last_y_pos: 0,
            pdf_snapx_refpos: 0,
            pdf_snapy_refpos: 0,
            count_do_snapy: 0,
            pdf_retval: 0,
            cur_page_width: 0,
            cur_page_height: 0,
            cur_h_offset: 0,
            cur_v_offset: 0,
            pdf_obj_list: 0,
            pdf_xform_list: 0,
            pdf_ximage_list: 0,
            last_thread: 0,
            pdf_thread_ht: 0,
            pdf_thread_dp: 0,
            pdf_thread_wd: 0,
            pdf_last_thread_id: 0,
            pdf_last_thread_named_id: false,
            pdf_thread_level: 0,
            pdf_annot_list: 0,
            pdf_link_list: 0,
            pdf_dest_list: 0,
            pdf_bead_list: 0,
            pdf_obj_count: 0,
            pdf_xform_count: 0,
            pdf_ximage_count: 0,
            pdf_cur_form: 0,
            pdf_first_outline: 0,
            pdf_last_outline: 0,
            pdf_parent_outline: 0,
            pdf_xform_width: 0,
            pdf_xform_height: 0,
            pdf_xform_depth: 0,
            pdf_info_toks: 0,
            pdf_catalog_toks: 0,
            pdf_catalog_openaction: 0,
            pdf_names_toks: 0,
            pdf_dest_names_ptr: 0,
            dest_names_size: 0,
            dest_names: zero(),
            pk_dpi: 0,
            image_orig_x: 0,
            image_orig_y: 0,
            pdf_trailer_toks: 0,
            pdf_trailer_id_toks: 0,
            gen_faked_interword_space: false,
            gen_running_link: false,
            pdf_space_font_name: 0,
            pdf_link_stack: boxed(10),
            pdf_link_stack_ptr: 0,
            is_shipping_page: false,
            etex_mode: 0,
            eof_seen: boxed(15),
            lr_ptr: 0,
            lr_problems: 0,
            cur_dir: 0,
            pseudo_files: 0,
            grp_stack: boxed(16),
            if_stack: boxed(16),
            max_reg_num: 0,
            max_reg_help_line: 0,
            sa_root: boxed(7),
            cur_ptr: 0,
            sa_null: zero(),
            sa_chain: 0,
            sa_level: 0,
            last_line_fill: 0,
            do_last_line_fit: false,
            active_node_size: 0,
            fill_width: boxed(3),
            best_pl_short: boxed(4),
            best_pl_glue: boxed(4),
            hyph_start: 0,
            hyph_index: 0,
            disc_ptr: boxed(3),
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
pub mod part_07b_random_numbers;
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
pub mod part_32a_pdftex_basic;
pub mod part_32b_pdftex_output_low_level_subroutines;
pub mod part_32c_pdf_page_description;
pub mod part_32d_the_cross_reference_table;
pub mod part_32e_font_processing;
pub mod part_32f_pdf_shipping_out;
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
pub mod part_53a_the_extended_features_of_e_tex;
pub mod part_54_system_dependent_changes;
pub mod part_55_index;
include!("clock.rs");
include!("search.rs");
include!("regex.rs");
include!("memory.rs");

// The C and C++ of TeX Live's pdfTeX, with what they use of xpdf, libpng, zlib
// and libmd5, as Rust, by //rust/texlive_c:pdftex_c.
include!("pdftex_c/texts.rs");
include!("pdftex_c/records.rs");
include!("pdftex_c/state.rs");
include!("pdftex_c/dispatch.rs");
include!("pdftex_c/pdftoepdf.rs");
include!("pdftex_c/FoFiBase.rs");
include!("pdftex_c/FoFiIdentifier.rs");
include!("pdftex_c/FoFiTrueType.rs");
include!("pdftex_c/FoFiType1.rs");
include!("pdftex_c/FoFiType1C.rs");
include!("pdftex_c/GHash.rs");
include!("pdftex_c/GList.rs");
include!("pdftex_c/GString.rs");
include!("pdftex_c/gfile.rs");
include!("pdftex_c/gmem.rs");
include!("pdftex_c/AcroForm.rs");
include!("pdftex_c/Annot.rs");
include!("pdftex_c/Array.rs");
include!("pdftex_c/BuiltinFont.rs");
include!("pdftex_c/BuiltinFontTables.rs");
include!("pdftex_c/CMap.rs");
include!("pdftex_c/Catalog.rs");
include!("pdftex_c/CharCodeToUnicode.rs");
include!("pdftex_c/Decrypt.rs");
include!("pdftex_c/Dict.rs");
include!("pdftex_c/Error.rs");
include!("pdftex_c/GfxFont.rs");
include!("pdftex_c/GlobalParams.rs");
include!("pdftex_c/JArithmeticDecoder.rs");
include!("pdftex_c/JBIG2Stream.rs");
include!("pdftex_c/JPXStream.rs");
include!("pdftex_c/Lexer.rs");
include!("pdftex_c/Link.rs");
include!("pdftex_c/NameToCharCode.rs");
include!("pdftex_c/Object.rs");
include!("pdftex_c/OptionalContent.rs");
include!("pdftex_c/Outline.rs");
include!("pdftex_c/PDFDoc.rs");
include!("pdftex_c/PSTokenizer.rs");
include!("pdftex_c/Page.rs");
include!("pdftex_c/Parser.rs");
include!("pdftex_c/SecurityHandler.rs");
include!("pdftex_c/Stream.rs");
include!("pdftex_c/TextString.rs");
include!("pdftex_c/UTF8.rs");
include!("pdftex_c/UnicodeMap.rs");
include!("pdftex_c/UnicodeRemapping.rs");
include!("pdftex_c/XFAScanner.rs");
include!("pdftex_c/XRef.rs");
include!("pdftex_c/Zoox.rs");
include!("pdftex_c/avl.rs");
include!("pdftex_c/avlstuff.rs");
include!("pdftex_c/epdf.rs");
include!("pdftex_c/mapfile.rs");
include!("pdftex_c/pkin.rs");
include!("pdftex_c/subfont.rs");
include!("pdftex_c/tounicode.rs");
include!("pdftex_c/utils.rs");
include!("pdftex_c/vfpacket.rs");
include!("pdftex_c/writeenc.rs");
include!("pdftex_c/writefont.rs");
include!("pdftex_c/writeimg.rs");
include!("pdftex_c/writejbig2.rs");
include!("pdftex_c/writejpg.rs");
include!("pdftex_c/writepng.rs");
include!("pdftex_c/writet1.rs");
include!("pdftex_c/writet3.rs");
include!("pdftex_c/writettf.rs");
include!("pdftex_c/writezip.rs");
include!("pdftex_c/png.rs");
include!("pdftex_c/pngerror.rs");
include!("pdftex_c/pngget.rs");
include!("pdftex_c/pngmem.rs");
include!("pdftex_c/pngread.rs");
include!("pdftex_c/pngrio.rs");
include!("pdftex_c/pngrtran.rs");
include!("pdftex_c/pngrutil.rs");
include!("pdftex_c/pngset.rs");
include!("pdftex_c/pngtrans.rs");
include!("pdftex_c/adler32.rs");
include!("pdftex_c/crc32.rs");
include!("pdftex_c/deflate.rs");
include!("pdftex_c/inffast.rs");
include!("pdftex_c/inflate.rs");
include!("pdftex_c/inftrees.rs");
include!("pdftex_c/trees.rs");
include!("pdftex_c/zutil.rs");
include!("pdftex_c/md5.rs");
include!("pdftex_c/externals.rs");
include!("pdftex_externals.rs");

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
