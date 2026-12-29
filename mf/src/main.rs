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
pub use part_04_string_handling::*;
pub use part_05_on_line_and_off_line_printing::*;
pub use part_06_reporting_errors::*;
pub use part_08_algebraic_and_transcendental_functions::*;
pub use part_09_packed_data::*;
pub use part_12_the_command_codes::*;
pub use part_13_the_hash_table::*;
pub use part_14_token_lists::*;
pub use part_15_data_structures_for_variables::*;
pub use part_16_saving_and_restoring_equivalents::*;
pub use part_17_data_structures_for_paths::*;
pub use part_18_choosing_control_points::*;
pub use part_19_generating_discrete_moves::*;
pub use part_20_edge_structures::*;
pub use part_21_subdivision_into_octants::*;
pub use part_23_polygonal_pens::*;
pub use part_26_direction_and_intersection_times::*;
pub use part_27_online_graphic_output::*;
pub use part_28_dynamic_linear_equations::*;
pub use part_31_input_stacks_and_states::*;
pub use part_33_getting_the_next_token::*;
pub use part_34_scanning_macro_definitions::*;
pub use part_36_conditional_processing::*;
pub use part_37_iterations::*;
pub use part_38_file_names::*;
pub use part_44_commands::*;
pub use part_45_font_metric_data::*;
pub use part_46_generic_font_file_format::*;
pub const POOL: &[u8] = b"11buffer size\n09pool size\n17number of strings\n03???\n28End of file on the terminal!\n02! \n42(That makes 100 errors; please try again.)\n02? \n22You want to edit file \n09 at line \n60Type <return> to proceed, S to scroll future error messages,\n44R to run without stopping, Q to run quietly,\n23I to insert something, \n20E to edit your file,\n561 or ... or 9 to ignore the next 1 to 9 tokens of input,\n22H for help, X to quit.\n13OK, entering \n09batchmode\n11nonstopmode\n10scrollmode\n03...\n07insert>\n44I have just deleted some text, as you asked.\n48You can now delete more, or insert, or whatever.\n50Sorry, I don't know how to help in this situation.\n36Maybe you should try asking a human?\n42Sorry, I already gave what help I could...\n59An error might have occurred before I noticed any problems.\n45``If all else fails, read the instructions.''\n00\n14Emergency stop\n35METAFONT capacity exceeded, sorry [\n44If you really absolutely need more capacity,\n35you can ask a wizard to enlarge me.\n19This can't happen (\n59I'm broken. Please show this to someone who can fix can fix\n35I can't go on meeting you like this\n55One of your faux pas seems to have wounded me deeply...\n59in fact, I'm barely conscious. Please fix it and try again.\n12Interruption\n09You rang?\n56Try to insert an instruction for me (e.g., `I show x;'),\n43unless you just want to quit by typing `X'.\n09Missing `\n19' has been inserted\n19Arithmetic overflow\n59Uh, oh. A little while ago one of the quantities that I was\n59computing got too large, so I'm afraid your answers will be\n55somewhat askew. You'll probably have to adopt different\n54tactics next time. But I shall try to carry on anyway.\n15Square root of \n23 has been replaced by 0\n52Since I don't take square roots of negative numbers,\n52I'm zeroing this one. Proceed, with fingers crossed.\n24Pythagorean subtraction \n03+-+\n13Logarithm of \n48Since I don't take logs of non-positive numbers,\n27angle(0,0) is taken as zero\n54The `angle' between two identical points is undefined.\n16main memory size\n24AVAIL list clobbered at \n31Double-AVAIL list clobbered at \n24Doubly free location at \n12Bad flag at \n14New busy locs:\n05LINK(\n05INFO(\n07vacuous\n07boolean\n15unknown boolean\n06string\n14unknown string\n03pen\n11unknown pen\n10future pen\n04path\n12unknown path\n07picture\n15unknown picture\n09transform\n04pair\n13known numeric\n09dependent\n15proto-dependent\n07numeric\n11independent\n10token list\n10structured\n16unsuffixed macro\n14suffixed macro\n09undefined\n04true\n05false\n11nullpicture\n07nullpen\n07jobname\n10readstring\n09pencircle\n13normaldeviate\n03odd\n05known\n07unknown\n03not\n07decimal\n07reverse\n08makepath\n07makepen\n11totalweight\n03oct\n03hex\n05ASCII\n04char\n06length\n13turningnumber\n05xpart\n05ypart\n06xxpart\n06xypart\n06yxpart\n06yypart\n04sqrt\n04mexp\n04mlog\n04sind\n04cosd\n05floor\n14uniformdeviate\n10charexists\n05angle\n05cycle\n02++\n02or\n03and\n02<=\n02>=\n02<>\n07rotated\n07slanted\n06scaled\n07shifted\n11transformed\n07xscaled\n07yscaled\n07zscaled\n17intersectiontimes\n09substring\n07subpath\n13directiontime\n05point\n10precontrol\n11postcontrol\n09penoffset\n02..\n13tracingtitles\n16tracingequations\n15tracingcapsules\n14tracingchoices\n12tracingspecs\n11tracingpens\n15tracingcommands\n15tracingrestores\n13tracingmacros\n12tracingedges\n13tracingoutput\n12tracingstats\n13tracingonline\n04year\n05month\n03day\n04time\n08charcode\n07charext\n06charwd\n06charht\n06chardp\n06charic\n06chardx\n06chardy\n10designsize\n04hppp\n04vppp\n07xoffset\n07yoffset\n07pausing\n12showstopping\n10fontmaking\n08proofing\n09smoothing\n12autorounding\n11granularity\n06fillin\n12turningcheck\n12warningcheck\n12boundarychar\n14a bad variable\n02fi\n08endgroup\n06enddef\n06endfor\n13 INACCESSIBLE\n09hash size\n06EQUIV(\n02::\n03||:\n02:=\n05addto\n02at\n07atleast\n10begingroup\n08controls\n04cull\n04curl\n10delimiters\n07display\n08everyjob\n06exitif\n11expandafter\n04from\n08inwindow\n07interim\n03let\n11newinternal\n02of\n10openwindow\n10randomseed\n04save\n10scantokens\n07shipout\n06skipto\n04step\n03str\n07tension\n02to\n05until\n05token\n05 ETC.\n10 CLOBBERED\n11 IMPOSSIBLE\n12 NONEXISTENT\n04 BAD\n02[]\n05(EXPR\n07(SUFFIX\n05(TEXT\n02->\n03>->\n08<expr>->\n19<expr>of<primary>->\n10<suffix>->\n08<text>->\n07(SAVED)\n03var\n02xx\n02xy\n02yx\n02yy\n08%CAPSULE\n05part \n06struct\n11{restoring \n04Path\n07{open?}\n10..control?\n03 ..\n06{curl \n10..tension \n05 and \n11..controls \n02??\n16, before choices\n15, after choices\n23Some number got too big\n46The path that I just computed is out of range.\n53So it will probably look funny. Proceed, for a laugh.\n09path size\n14Edge structure\n04row \n02 |\n31Scaled picture would be too big\n50I can't yscale the picture as requested---it would\n45make some coordinates too large or too small.\n42Proceed, and I'll omit the transformation.\n50I can't xscale the picture as requested---it would\n15move table size\n13Tracing edges\n09 (weight \n21(No new edges added.)\n10Cycle spec\n24 % beginning in octant `\n19% entering octant `\n08 & cycle\n03ENE\n03NNE\n03NNW\n03WNW\n03WSW\n03SSW\n03SSE\n03ESE\n14   ..controls \n11 % segment \n02 (\n33, before subdivision into octants\n19, after subdivision\n43, after subdivision and double autorounding\n36, after subdivision and autorounding\n18Curve out of range\n56At least one of the coordinates in the path I'm about to\n56digitize was really huge (potentially bigger than 4095).\n40So I've cut it back to the maximum size.\n41The results will probably be pretty wild.\n19rounding table size\n11Pen polygon\n09 .. cycle\n04 .. \n16 (newly created)\n13Pen too large\n59The cycle you specified has a coordinate of 4095.5 or more.\n55So I've replaced it by the trivial path `(0,0)..cycle'.\n24Pen cycle must be convex\n59The cycle you specified either has consecutive equal points\n54or turns right or turns through more than 360 degrees.\n16pen polygon size\n09@ Octant \n07 offset\n08), from \n04 to \n23@ retrograde line from \n18@ transition line \n07, from \n21independent variables\n03dep\n02*4\n20Value is too large (\n53The equation I just processed has given some variable\n54a value of 4096 or more. Continue and I'll try to cope\n47with that big value; but it might be dangerous.\n47(Set warningcheck:=0 to suppress this message.)\n05#### \n03## \n15Bad PREVDEP at \n16Out of order at \n18Redundant equation\n43I already knew that this equation was true.\n50But perhaps no harm has been done; let's continue.\n23[unknown command code!]\n03<*>\n08<insert>\n12<scantokens>\n02l.\n10<forever> \n11<argument> \n16<recently read> \n19<to be read again> \n16<inserted text> \n05<for(\n03)> \n16input stack size\n17text input levels\n08endinput\n47Incomplete if; all text was ignored after line \n51A forbidden `outer' token occurred in skipped text.\n58This kind of error happens when you say `if...' and forget\n57the matching `fi'. I've inserted a `fi'; this might work.\n53The file ended while I was skipping conditional text.\n10File ended\n21Forbidden token found\n16 while scanning \n41I suspect you have forgotten an `enddef',\n52causing me to read past where you wanted me to stop.\n49I'll try to recover; but if the error is serious,\n51you'd better type `E' or `X' now and fix your file.\n27to the end of the statement\n42A previous error seems to have propagated,\n15a text argument\n45It seems that a right delimiter was left out,\n18the definition of \n14the text of a \n05 loop\n41I suspect you have forgotten an `endfor',\n08Runaway \n05text?\n11definition?\n05loop?\n39Text line contains an invalid character\n53A funny symbol that I can't read has just been input.\n48Continue, and I'll forget that it ever happened.\n40Incomplete string token has been flushed\n53Strings should finish on the same line as they began.\n50I've deleted the partial string; you might want to\n48insert another by typing, e.g., `I\"new string\"'.\n32Enormous number has been reduced\n52I can't handle numbers bigger than about 4095.99998;\n53so I've changed your constant to that maximum amount.\n36(Please type a command or say `end')\n37*** (job aborted, no legal end found)\n02=>\n03def\n06vardef\n10primarydef\n12secondarydef\n11tertiarydef\n03for\n11forsuffixes\n07forever\n05quote\n02#@\n02@#\n31Missing symbolic token inserted\n52Sorry: You can't redefine a number, string, or expr.\n49I've inserted an inaccessible symbol so that your\n60definition will be completed without mixing me up too badly.\n51Sorry: You can't redefine my error-recovery tokens.\n50The next thing in this `def' should have been `=',\n54because I've already looked at the definition heading.\n49But don't worry; I'll pretend that an equals sign\n45was present. Everything from here to `enddef'\n43will be the replacement text of this macro.\n04expr\n06suffix\n04text\n07primary\n09secondary\n08tertiary\n41This variable already starts with a macro\n44After `vardef a' you can't say `vardef a.b'.\n40So I'll have to discard this definition.\n46Missing parameter type; `expr' will be assumed\n52You should've had `expr' or `suffix' or `text' here.\n20parameter stack size\n14Extra `endfor'\n40I'm not currently working on a for loop,\n40so I had better not try to end anything.\n05input\n09Lost loop\n53I'm confused; after exiting from a loop, I still seem\n53to want to repeat it. I'll try to forget the problem.\n22No loop is in progress\n51Why say `exitif' when there's nothing to exit from?\n58After `exitif <boolean expr>' I expect to see a semicolon.\n35I shall pretend that one was there.\n20*** (loop confusion)\n12Not a string\n41I'm going to flush this expression, since\n48scantokens should be followed by a known string.\n03)<-\n22Too many arguments to \n11  Missing `\n52I'm going to assume that the comma I just read was a\n57right delimiter, and then I'll begin expanding the macro.\n55You might want to delete some tokens before continuing.\n20Missing argument to \n48That macro has more parameters than you thought.\n54I'll continue by pretending that each missing argument\n23is either zero or null.\n54I've finished reading a macro argument and am about to\n56read another; the arguments weren't delimited correctly.\n51I've gotten to the end of the macro parameter list.\n05 for \n57I've got the first argument; will look now for the other.\n02if\n04else\n06elseif\n49There should've been a colon after the condition.\n06{true}\n07{false}\n06Extra \n43I'm ignoring this; it doesn't match any if.\n09Improper \n38When you say `for x=a step b until c',\n43the initial value `a' and the step size `b'\n55and the final value `c' must have known numeric values.\n57The next thing in this loop should have been `=' or `:='.\n47was present, and I'll look for the values next.\n51The next thing in this loop should have been a `:'.\n41So I'll pretend that a colon was present;\n50everything from here to `endfor' will be iterated.\n07 ENDFOR\n12{loop value=\n13initial value\n09step size\n47I assume you meant to say `until' after `step'.\n48So I'll look for the final value and colon next.\n11final value\n09MFinputs:\n05.base\n15input file name\n19I can't find file `\n23I can't write on file `\n02'.\n03.mf\n20Please type another \n45*** (job aborted, file error in nonstop mode)\n02: \n05mfput\n04.log\n02**\n20transcript file name\n02  \n20file name for output\n37File names can't appear within macros\n46Sorry...I've converted what follows to tokens,\n37possibly garbaging the name you gave.\n51Please delete the tokens and insert the name again.\n03exp\n26 (see the transcript file)\n13 (future pen)\n10linearform\n03>> \n07recycle\n04### \n03 = \n09A primary\n30 expression can't begin with `\n58I'm afraid I need some sort of value in order to continue,\n49so I've tentatively inserted `0'. You may want to\n43delete this zero and insert something else;\n50see Chapter 27 of The METAFONTbook for an example.\n39Nonnumeric ypart has been replaced by 0\n48I thought you were giving me a pair `(x,y)'; but\n50after finding a nice xpart `x' I found a ypart `y'\n54that isn't of numeric type. So I've changed y to zero.\n59(The y that I didn't like appears above the error message.)\n22A group begun on line \n12 never ended\n56I saw a `begingroup' back there that hasn't been matched\n47by `endgroup'. So I've inserted `endgroup' now.\n16Division by zero\n43I'll pretend that you meant to divide by 1.\n44Improper subscript has been replaced by zero\n54A bracketed subscript must have a known numeric value;\n59unfortunately, what I found was the value that appears just\n55above this error message. So I'll try a zero subscript.\n09Variable \n21 has been obliterated\n54It seems you did a nasty thing---probably by accident,\n46but nevertheless you nearly hornswoggled me...\n50While I was evaluating the right-hand side of this\n51command, something happened, and the left-hand side\n52is no longer a variable! So I won't change anything.\n51While I was evaluating the suffix of this variable,\n55something was redefined, and it's no longer a variable!\n59In order to get back on my feet, I've inserted `0' instead.\n04copy\n47I've scanned an expression of the form `a[b,c',\n41so a right bracket should have come next.\n51I've seen a `[' and a subscript value, in a suffix,\n11A secondary\n10A tertiary\n24Pen path must be a cycle\n39I can't make a pen from the given path.\n02An\n49Undefined coordinates have been replaced by (0,0)\n49I need x and y numbers for this part of the path.\n42The value I found (see above) was no good;\n48so I'll try to keep going by using zero instead.\n45(Chapter 27 of The METAFONTbook explains that\n36you might want to type `I ???' now.)\n45Undefined x coordinate has been replaced by 0\n51I need a `known' x value for this part of the path.\n45Undefined y coordinate has been replaced by 0\n51I need a `known' y value for this part of the path.\n49I've scanned a direction spec for part of a path,\n39so a right brace should have come next.\n36Improper curl has been replaced by 1\n43A curl must be a known, nonnegative number.\n46I've got the x coordinate of a path direction;\n36will look for the y coordinate next.\n45A path join command should end with two dots.\n34Improper tension has been set to 1\n53The expression above should have been a number >=3/4.\n46Paths don't touch; `&' will be changed to `..'\n48When you join paths `p&q', the ending point of p\n49must be exactly equal to the starting point of q.\n53So I'm going to pretend that you said `p..q' instead.\n46Undefined condition will be treated as `false'\n53The expression shown above should have had a definite\n48true-or-false value. I'm changing it to `false'.\n40*** (cannot readstring in nonstop modes)\n12unknown pair\n15unknown numeric\n17Not implemented: \n59I'm afraid I don't know how to apply that operation to that\n53particular type. Continue, and I'll simply return the\n54argument (shown above) as the result of the operation.\n02)}\n30String contains illegal digits\n55I zeroed out characters that weren't in the range 0..7.\n48I zeroed out characters that weren't hex digits.\n18Number too large (\n57I have trouble with numbers greater than 4095; watch out.\n58combination of types. Continue, and I'll return the second\n52argument (see above) as the result of the operation.\n02{(\n49The quantities shown above have not been equated.\n60Oh dear. I can't decide if the expression above is positive,\n59negative, or zero. So this comparison test won't be `true'.\n41Unknown relation will be considered false\n03)*(\n58You're trying to divide the quantity shown above the error\n55message by zero. I'm going to divide it by one instead.\n32Improper transformation argument\n46The expression shown above has the wrong type,\n39so I can't transform anything using it.\n37Transform components aren't all known\n56I'm unable to apply a partially specified transformation\n42except to a fully known pair or transform.\n31That transformation is too hard\n49I can apply complicated transformations to paths,\n49but I can only do integer operations on pictures.\n16Too far to shift\n49I can't shift the picture as requested---it would\n30A statement can't begin with `\n51I was looking for the beginning of a new statement.\n58If you just proceed without changing anything, I'll ignore\n56everything up to the next `;'. Please insert a semicolon\n58now in front of anything that you don't want me to delete.\n52(See Chapter 27 of The METAFONTbook for an example.)\n28Extra tokens will be flushed\n59I've just read as much of that statement as I could fathom,\n59so a semicolon should have been next. It's very puzzling...\n53but I'll try to get myself back together, by ignoring\n19Isolated expression\n40I couldn't find an `=' or `:=' after the\n50expression that is shown above this error message,\n44so I guess I'll just ignore it and carry on.\n36Improper `:=' will be changed to `='\n54I didn't find a variable name at the left of the `:=',\n50so I'm going to pretend that you said `=' instead.\n03)=(\n19Internal quantity `\n28' must receive a known value\n56I can't set an internal quantity to anything but a known\n54numeric value, so I'll have to ignore this assignment.\n30Equation cannot be performed (\n58I'm sorry, but I don't know how to make such things equal.\n55(See the two expressions just above the error message.)\n34Redundant or inconsistent equation\n56An equation between already-known quantities can't help.\n50But don't worry; continue and I'll just ignore it.\n21Inconsistent equation\n58The equation I just read contradicts what was said before.\n09 (off by \n48Declared variable conflicts with previous vardef\n56You can't use, e.g., `numeric foo[]' after `vardef foo'.\n51Proceed, and I'll ignore the illegal redeclaration.\n51Illegal suffix of declared variable will be flushed\n50Variables in declarations must consist entirely of\n46names and collective subscripts, e.g., `x[]a'.\n57Are you trying to use a reserved word in a variable name?\n43I'm going to discard the junk I found here,\n51up to the next comma or the end of the declaration.\n49Explicit subscripts like `x15a' aren't permitted.\n16Extra `endgroup'\n44I'm not currently working on a `begingroup',\n03end\n04dump\n46Always say `randomseed:=<numeric expression>'.\n29Unknown value will be ignored\n48Your expression was too random for me to handle,\n43so I won't change the random seed just now.\n13{randomseed:=\n13errorstopmode\n05inner\n05outer\n55I found no right delimiter to match a left one. So I've\n56put one in, behind the scenes; this may fix the problem.\n11The token `\n32' is no longer a right delimiter\n48Strange: This token has lost its former meaning!\n44I'll read it as a right delimiter this time;\n43but watch out, I'll probably miss it later.\n10(%CAPSULE)\n28' isn't an internal quantity\n55Something like `tracingonline' should follow `interim'.\n46You should have said `let symbol = something'.\n55was present. The next token I read will be `something'.\n19number of internals\n09showtoken\n09showstats\n04show\n12showvariable\n16showdependencies\n02> \n08(outer) \n03lef\n04righ\n25t delimiter that matches \n03tag\n08variable\n06macro:\n09'd macro:\n17[repeat the loop]\n13Memory usage \n17 still untouched)\n13String usage \n07=macro:\n02OK\n56This isn't an error message; I'm just showing something.\n07contour\n10doublepath\n04also\n07withpen\n10withweight\n08dropping\n07keeping\n13Improper type\n54Next time say `withweight <known numeric expression>';\n55I'll ignore the bad `with' clause and look for another.\n47Next time say `withpen <known pen expression>';\n40Weight must be -3, -2, -1, +1, +2, or +3\n20 is the wrong type (\n45I was looking for a \"known\" picture variable.\n37So I'll not change anything just now.\n23Not a suitable variable\n61At this point I needed to see the name of a picture variable.\n58(Or perhaps you have indeed presented me with one; I might\n59have missed it, if it wasn't followed by the proper token.)\n16Improper `addto'\n54This expression should have specified a known picture.\n46This expression should have been a known path.\n11Not a cycle\n58That contour should have ended with `..cycle' or `&cycle'.\n37Strange path (turning number is zero)\n43Backwards path (turning number is negative)\n53The path doesn't have a counterclockwise orientation,\n41so I'll probably have trouble drawing it.\n51(See Chapter 27 of The METAFONTbook for more help.)\n17Bad window number\n42It should be the number of an open window.\n21Improper `openwindow'\n52Say `openwindow k from (r0,c0) to (r1,c1) at (x,y)',\n57where all quantities are known and k is between 0 and 15.\n19Bad culling amounts\n44Always cull by known amounts that exclude 0.\n07message\n10errmessage\n07errhelp\n46A message should be a known string expression.\n32(That was another `errmessage'.)\n51This error message was generated by an `errmessage'\n43command, so I can't give any explicit help.\n51Pretend that you're Miss Marple: Examine all clues,\n41and deduce the truth by inspired guesses.\n09Enormous \n17 has been reduced\n48Font metric dimensions must be less than 2048pt.\n08charlist\n08ligtable\n10extensible\n10headerbyte\n09fontdimen\n35Invalid code has been replaced by 0\n54I was looking for a number between 0 and 255, or for a\n55string of length 1. Didn't find it; will use 0 instead.\n10Character \n02||\n05code \n12 is already \n13in a ligtable\n13in a charlist\n51It's not legal to label a character more than once.\n17Improper location\n43I was looking for a known, positive number.\n50For safety's sake I'll ignore the present command.\n57A colon should follow a headerbyte or fontdimen location.\n21Illegal ligtable step\n38I was looking for `=:' or `kern' here.\n13ligtable size\n02=:\n03=:|\n04=:|>\n03|=:\n04|=:>\n04|=:|\n05|=:|>\n06|=:|>>\n04kern\n15Too far to skip\n57At most 127 lig/kern steps can separate skipto1 from 1::.\n13Improper kern\n51The amount of kern should be a known numeric value.\n39I'm processing `extensible c: t,m,b,r'.\n23Improper font parameter\n06(some \n41 values had to be adjusted by as much as \n03pt)\n47(illegal design size has been changed to 128pt)\n04.tfm\n26file name for font metrics\n24Font metrics written on \n13(local label \n15:: was missing)\n24(a font metric dimension\n23 font metric dimensions\n21 had to be decreased)\n17 METAFONT output \n03.gf\n02gf\n19 (just shipped out)\n51(There's unbounded black in character shipped out!)\n07special\n10numspecial\n21Unsuitable expression\n59The expression shown above has the wrong type to be output.\n06title \n18Output written on \n10 character\n02, \n08 bytes).\n08 (INIMF)\n25 strings of total length \n43 memory locations dumped; current usage is \n16 symbolic tokens\n17 (preloaded base=\n14base file name\n26Beginning to dump on file \n22Transcript written on \n02 )\n19(end occurred when \n09 on line \n16 was incomplete)\n52(see the transcript file for additional information)\n33(dump is performed only by INIMF)\n21debug # (-1 to exit):\n*461259239\n";
#[derive(Clone, Copy)]
pub struct TwoHalves {
    pub bytes: [u8; 4],
}
impl TwoHalves {
    pub fn rh(&self) -> i32 {
        get_u16(&self.bytes, 0)
    }
    pub fn set_rh(&mut self, v: i32) {
        put_u16(&mut self.bytes, 0, v);
    }
    pub fn lh(&self) -> i32 {
        get_u16(&self.bytes, 2)
    }
    pub fn set_lh(&mut self, v: i32) {
        put_u16(&mut self.bytes, 2, v);
    }
    pub fn b0(&self) -> i32 {
        get_u8(&self.bytes, 2)
    }
    pub fn set_b0(&mut self, v: i32) {
        put_u8(&mut self.bytes, 2, v);
    }
    pub fn b1(&self) -> i32 {
        get_u8(&self.bytes, 3)
    }
    pub fn set_b1(&mut self, v: i32) {
        put_u8(&mut self.bytes, 3, v);
    }
}
impl Zero for TwoHalves {
    fn zero() -> Self {
        TwoHalves { bytes: zero() }
    }
}
impl Item for TwoHalves {
    fn size() -> usize {
        4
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
    pub bytes: [u8; 4],
}
impl FourQuarters {
    pub fn b0(&self) -> i32 {
        get_u8(&self.bytes, 0)
    }
    pub fn set_b0(&mut self, v: i32) {
        put_u8(&mut self.bytes, 0, v);
    }
    pub fn b1(&self) -> i32 {
        get_u8(&self.bytes, 1)
    }
    pub fn set_b1(&mut self, v: i32) {
        put_u8(&mut self.bytes, 1, v);
    }
    pub fn b2(&self) -> i32 {
        get_u8(&self.bytes, 2)
    }
    pub fn set_b2(&mut self, v: i32) {
        put_u8(&mut self.bytes, 2, v);
    }
    pub fn b3(&self) -> i32 {
        get_u8(&self.bytes, 3)
    }
    pub fn set_b3(&mut self, v: i32) {
        put_u8(&mut self.bytes, 3, v);
    }
}
impl Zero for FourQuarters {
    fn zero() -> Self {
        FourQuarters { bytes: zero() }
    }
}
impl Item for FourQuarters {
    fn size() -> usize {
        4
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
    pub bytes: [u8; 4],
}
impl MemoryWord {
    pub fn int(&self) -> i32 {
        get_i32(&self.bytes, 0)
    }
    pub fn set_int(&mut self, v: i32) {
        put_i32(&mut self.bytes, 0, v);
    }
    pub fn hh(&self) -> TwoHalves {
        get_item(&self.bytes, 0)
    }
    pub fn set_hh(&mut self, v: TwoHalves) {
        put_item(&mut self.bytes, 0, &v);
    }
    pub fn hh_rh(&self) -> i32 {
        get_u16(&self.bytes, 0)
    }
    pub fn set_hh_rh(&mut self, v: i32) {
        put_u16(&mut self.bytes, 0, v);
    }
    pub fn hh_lh(&self) -> i32 {
        get_u16(&self.bytes, 2)
    }
    pub fn set_hh_lh(&mut self, v: i32) {
        put_u16(&mut self.bytes, 2, v);
    }
    pub fn hh_b0(&self) -> i32 {
        get_u8(&self.bytes, 2)
    }
    pub fn set_hh_b0(&mut self, v: i32) {
        put_u8(&mut self.bytes, 2, v);
    }
    pub fn hh_b1(&self) -> i32 {
        get_u8(&self.bytes, 3)
    }
    pub fn set_hh_b1(&mut self, v: i32) {
        put_u8(&mut self.bytes, 3, v);
    }
    pub fn qqqq(&self) -> FourQuarters {
        get_item(&self.bytes, 0)
    }
    pub fn set_qqqq(&mut self, v: FourQuarters) {
        put_item(&mut self.bytes, 0, &v);
    }
    pub fn qqqq_b0(&self) -> i32 {
        get_u8(&self.bytes, 0)
    }
    pub fn set_qqqq_b0(&mut self, v: i32) {
        put_u8(&mut self.bytes, 0, v);
    }
    pub fn qqqq_b1(&self) -> i32 {
        get_u8(&self.bytes, 1)
    }
    pub fn set_qqqq_b1(&mut self, v: i32) {
        put_u8(&mut self.bytes, 1, v);
    }
    pub fn qqqq_b2(&self) -> i32 {
        get_u8(&self.bytes, 2)
    }
    pub fn set_qqqq_b2(&mut self, v: i32) {
        put_u8(&mut self.bytes, 2, v);
    }
    pub fn qqqq_b3(&self) -> i32 {
        get_u8(&self.bytes, 3)
    }
    pub fn set_qqqq_b3(&mut self, v: i32) {
        put_u8(&mut self.bytes, 3, v);
    }
}
impl Zero for MemoryWord {
    fn zero() -> Self {
        MemoryWord { bytes: zero() }
    }
}
impl Item for MemoryWord {
    fn size() -> usize {
        4
    }
    fn load(b: &[u8]) -> Self {
        MemoryWord { bytes: bytes(b) }
    }
    fn save(&self, b: &mut [u8]) {
        b.copy_from_slice(&self.bytes);
    }
}
#[derive(Clone, Copy)]
pub struct InStateRecord {
    pub index_field: i32,
    pub start_field: i32,
    pub loc_field: i32,
    pub limit_field: i32,
    pub name_field: i32,
}
impl Zero for InStateRecord {
    fn zero() -> Self {
        InStateRecord {
            index_field: 0,
            start_field: 0,
            loc_field: 0,
            limit_field: 0,
            name_field: 0,
        }
    }
}
pub struct Mf {
    pub output: TextFile,
    /// Is some “constant” wrong?
    ///
    /// §13
    pub bad: i32,
    /// Specifies conversion of input characters.
    ///
    /// §20
    pub xord: Box<[u8]>,
    /// Specifies conversion of output characters.
    ///
    /// §20
    pub xchr: Box<[u8]>,
    /// On some systems this may be a `record` variable.
    ///
    /// §25
    pub name_of_file: Box<[u8]>,
    /// This many characters are actually relevant in `name_of_file` (the rest are blank).
    ///
    /// §25
    pub name_length: i32,
    /// Lines of characters being read.
    ///
    /// §29
    pub buffer: Box<[u8]>,
    /// The first unused position in `buffer`.
    ///
    /// §29
    pub first: i32,
    /// End of the line just input to `buffer`.
    ///
    /// §29
    pub last: i32,
    /// Largest index used in `buffer`.
    ///
    /// §29
    pub max_buf_stack: i32,
    /// The terminal as an input file.
    ///
    /// §31
    pub term_in: TextFile,
    /// The terminal as an output file.
    ///
    /// §31
    pub term_out: TextFile,
    /// The characters.
    ///
    /// §38
    pub str_pool: Box<[u8]>,
    /// The starting pointers.
    ///
    /// §38
    pub str_start: Box<[u16]>,
    /// First unused position in `str_pool`.
    ///
    /// §38
    pub pool_ptr: i32,
    /// Number of the current string being created.
    ///
    /// §38
    pub str_ptr: i32,
    /// The starting value of `pool_ptr`.
    ///
    /// §38
    pub init_pool_ptr: i32,
    /// The starting value of `str_ptr`.
    ///
    /// §38
    pub init_str_ptr: i32,
    /// The maximum so far of `pool_ptr`.
    ///
    /// §38
    pub max_pool_ptr: i32,
    /// The maximum so far of `str_ptr`.
    ///
    /// §38
    pub max_str_ptr: i32,
    /// §42
    pub str_ref: Box<[u8]>,
    /// The string-pool file output by `TANGLE`.
    ///
    /// §50
    pub pool_file: TextFile,
    /// Transcript of METAFONT session.
    ///
    /// §54
    pub log_file: TextFile,
    /// Where to print a message.
    ///
    /// §54
    pub selector: i32,
    /// Digits in a number being output.
    ///
    /// §54
    pub dig: Box<[u8]>,
    /// The number of characters recently printed.
    ///
    /// §54
    pub tally: i32,
    /// The number of characters on the current terminal line.
    ///
    /// §54
    pub term_offset: i32,
    /// The number of characters on the current file line.
    ///
    /// §54
    pub file_offset: i32,
    /// Circular buffer for pseudoprinting.
    ///
    /// §54
    pub trick_buf: Box<[u8]>,
    /// Threshold for pseudoprinting, explained later.
    ///
    /// §54
    pub trick_count: i32,
    /// Another variable for pseudoprinting.
    ///
    /// §54
    pub first_count: i32,
    /// Current level of interaction.
    ///
    /// §68
    pub interaction: i32,
    /// Is it safe for `error` to call `get_next`?
    ///
    /// §71
    pub deletions_allowed: bool,
    /// Has the source input been clean so far?
    ///
    /// §71
    pub history: i32,
    /// The number of scrolled errors since the last statement ended.
    ///
    /// §71
    pub error_count: i32,
    /// Helps for the next `error`.
    ///
    /// §74
    pub help_line: Box<[u16]>,
    /// The number of help lines present.
    ///
    /// §74
    pub help_ptr: i32,
    /// Should the `err_help` string be shown?
    ///
    /// §74
    pub use_err_help: bool,
    /// A string set up by `errhelp`.
    ///
    /// §74
    pub err_help: i32,
    /// Should METAFONT pause for instructions?
    ///
    /// §91
    pub interrupt: i32,
    /// Should interrupts be observed?
    ///
    /// §91
    pub ok_to_interrupt: bool,
    /// Has arithmetic overflow occurred recently?
    ///
    /// §97
    pub arith_error: bool,
    /// Powers of two.
    ///
    /// §129
    pub two_to_the: Box<[i32]>,
    /// Special logarithms.
    ///
    /// §129
    pub spec_log: Box<[i32]>,
    /// `$\arctan2^{-k}$ times $2^{20}\cdot180/\pi$`.
    ///
    /// §137
    pub spec_atan: Box<[i32]>,
    /// Results computed by `n_sin_cos`.
    ///
    /// §144
    pub n_sin: i32,
    /// Results computed by `n_sin_cos`.
    ///
    /// §144
    pub n_cos: i32,
    /// The last 55 random values generated.
    ///
    /// §148
    pub randoms: Box<[i32]>,
    /// The number of unused `randoms`.
    ///
    /// §148
    pub j_random: i32,
    /// The big dynamic storage area.
    ///
    /// §159
    pub mem: Box<[MemoryWord]>,
    /// The largest location of variable-size memory in use.
    ///
    /// §159
    pub lo_mem_max: i32,
    /// The smallest location of one-word memory in use.
    ///
    /// §159
    pub hi_mem_min: i32,
    /// How much memory is in use.
    ///
    /// §160
    pub var_used: i32,
    /// How much memory is in use.
    ///
    /// §160
    pub dyn_used: i32,
    /// Head of the list of available one-word nodes.
    ///
    /// §161
    pub avail: i32,
    /// The last one-word node used in `mem`.
    ///
    /// §161
    pub mem_end: i32,
    /// Points to some node in the list of empties.
    ///
    /// §166
    pub rover: i32,
    /// The values of internal quantities.
    ///
    /// §190
    pub internal: Box<[i32]>,
    /// Their names.
    ///
    /// §190
    pub int_name: Box<[u16]>,
    /// The maximum internal quantity defined so far.
    ///
    /// §190
    pub int_ptr: i32,
    /// §196
    pub old_setting: i32,
    /// Date and time supplied by external system.
    ///
    /// §196
    pub sys_time: i32,
    /// Date and time supplied by external system.
    ///
    /// §196
    pub sys_day: i32,
    /// Date and time supplied by external system.
    ///
    /// §196
    pub sys_month: i32,
    /// Date and time supplied by external system.
    ///
    /// §196
    pub sys_year: i32,
    /// The class numbers.
    ///
    /// §198
    pub char_class: Box<[u8]>,
    /// Allocation pointer for `hash`.
    ///
    /// §200
    pub hash_used: i32,
    /// Total number of known identifiers.
    ///
    /// §200
    pub st_count: i32,
    /// The hash table.
    ///
    /// §201
    pub hash: Box<[TwoHalves]>,
    /// The equivalents.
    ///
    /// §201
    pub eqtb: Box<[TwoHalves]>,
    /// (global) parameter to the `forward` procedures.
    ///
    /// §225
    pub g_pointer: i32,
    /// §230
    pub big_node_size: Box<[u8]>,
    /// The most recently saved item.
    ///
    /// §250
    pub save_ptr: i32,
    /// The node that links to the beginning of a path.
    ///
    /// §267
    pub path_tail: i32,
    /// Knot differences.
    ///
    /// §279
    pub delta_x: Box<[i32]>,
    /// Knot differences.
    ///
    /// §279
    pub delta_y: Box<[i32]>,
    /// Knot differences.
    ///
    /// §279
    pub delta: Box<[i32]>,
    /// Turning angles.
    ///
    /// §279
    pub psi: Box<[i32]>,
    /// Values of `θ_k`.
    ///
    /// §283
    pub theta: Box<[i32]>,
    /// Values of `u_k`.
    ///
    /// §283
    pub uu: Box<[i32]>,
    /// Values of `v_k`.
    ///
    /// §283
    pub vv: Box<[i32]>,
    /// Values of `w_k`.
    ///
    /// §283
    pub ww: Box<[i32]>,
    /// Sines and cosines.
    ///
    /// §298
    pub st: i32,
    /// Sines and cosines.
    ///
    /// §298
    pub ct: i32,
    /// Sines and cosines.
    ///
    /// §298
    pub sf: i32,
    /// Sines and cosines.
    ///
    /// §298
    pub cf: i32,
    /// The recorded moves.
    ///
    /// §308
    pub move_: Box<[i32]>,
    /// The number of items in the `move` list.
    ///
    /// §308
    pub move_ptr: i32,
    /// §309
    pub bisect_stack: Box<[i32]>,
    /// §309
    pub bisect_ptr: i32,
    /// The edge structure of current interest.
    ///
    /// §327
    pub cur_edges: i32,
    /// The edge weight of current interest.
    ///
    /// §327
    pub cur_wt: i32,
    /// `x` coordinate most recently shown in a trace.
    ///
    /// §371
    pub trace_x: i32,
    /// `y` coordinate most recently shown in a trace.
    ///
    /// §371
    pub trace_y: i32,
    /// `y` coordinate most recently encountered.
    ///
    /// §371
    pub trace_yy: i32,
    /// The current octant of interest.
    ///
    /// §379
    pub octant: i32,
    /// Outputs of `skew`, `unskew`, and a few other routines.
    ///
    /// §389
    pub cur_x: i32,
    /// Outputs of `skew`, `unskew`, and a few other routines.
    ///
    /// §389
    pub cur_y: i32,
    /// §395
    pub octant_dir: Box<[u16]>,
    /// The principal output of `make_spec`.
    ///
    /// §403
    pub cur_spec: i32,
    /// Another output of `make_spec`.
    ///
    /// §403
    pub turning_number: i32,
    /// An implicit input of `make_spec`, used in autorounding.
    ///
    /// §403
    pub cur_pen: i32,
    /// Likewise.
    ///
    /// §403
    pub cur_path_type: i32,
    /// Coordinates must be at most this big.
    ///
    /// §403
    pub max_allowed: i32,
    /// Data for `make_safe`.
    ///
    /// §427
    pub before: Box<[i32]>,
    /// Data for `make_safe`.
    ///
    /// §427
    pub after: Box<[i32]>,
    /// Reference back to the path.
    ///
    /// §427
    pub node_to_round: Box<[u16]>,
    /// How many are being used.
    ///
    /// §427
    pub cur_rounding_ptr: i32,
    /// How many have been used.
    ///
    /// §427
    pub max_rounding_ptr: i32,
    /// The current granularity (which normally is `unity`).
    ///
    /// §430
    pub cur_gran: i32,
    /// §448
    pub octant_number: Box<[u8]>,
    /// §448
    pub octant_code: Box<[u8]>,
    /// Should we make U-turns in the English manner?
    ///
    /// §455
    pub rev_turns: bool,
    /// §461
    pub y_corr: Box<[u8]>,
    /// §461
    pub xy_corr: Box<[u8]>,
    /// §461
    pub z_corr: Box<[u8]>,
    /// §461
    pub x_corr: Box<[i16]>,
    /// Lattice point coordinates.
    ///
    /// §464
    pub m0: i32,
    /// Lattice point coordinates.
    ///
    /// §464
    pub n0: i32,
    /// Lattice point coordinates.
    ///
    /// §464
    pub m1: i32,
    /// Lattice point coordinates.
    ///
    /// §464
    pub n1: i32,
    /// Displacement corrections.
    ///
    /// §464
    pub d0: i32,
    /// Displacement corrections.
    ///
    /// §464
    pub d1: i32,
    /// §507
    pub env_move: Box<[i32]>,
    /// Either 0 or 3, usually.
    ///
    /// §552
    pub tol_step: i32,
    /// Controls and results of `cubic_intersection`.
    ///
    /// §555
    pub cur_t: i32,
    /// Controls and results of `cubic_intersection`.
    ///
    /// §555
    pub cur_tt: i32,
    /// This many backtracks before giving up.
    ///
    /// §555
    pub time_to_go: i32,
    /// Maximum of `2^(l+1)` so far achieved.
    ///
    /// §555
    pub max_t: i32,
    /// The components of `Δ=2^l(w_0-z_0)`.
    ///
    /// §557
    pub delx: i32,
    /// The components of `Δ=2^l(w_0-z_0)`.
    ///
    /// §557
    pub dely: i32,
    /// Bound on the uncertainty in the overlap test.
    ///
    /// §557
    pub tol: i32,
    /// Pointers to the current packets of interest.
    ///
    /// §557
    pub uv: i32,
    /// Pointers to the current packets of interest.
    ///
    /// §557
    pub xy: i32,
    /// `tol_step` times the bisection level.
    ///
    /// §557
    pub three_l: i32,
    /// Best approximations known to the answers.
    ///
    /// §557
    pub appr_t: i32,
    /// Best approximations known to the answers.
    ///
    /// §557
    pub appr_tt: i32,
    /// Have the screen primitives been initialized?
    ///
    /// §569
    pub screen_started: bool,
    /// Is it legitimate to call `blank_rectangle`, `paint_row`, and `update_screen`?
    ///
    /// §569
    pub screen_ok: bool,
    /// Has this window been opened?
    ///
    /// §572
    pub window_open: Box<[bool]>,
    /// Leftmost column position on screen.
    ///
    /// §572
    pub left_col: Box<[u16]>,
    /// Rightmost column position, plus 1.
    ///
    /// §572
    pub right_col: Box<[u16]>,
    /// Topmost row position on screen.
    ///
    /// §572
    pub top_row: Box<[u16]>,
    /// Bottommost row position, plus 1.
    ///
    /// §572
    pub bot_row: Box<[u16]>,
    /// Offset between user and screen columns.
    ///
    /// §572
    pub m_window: Box<[i32]>,
    /// Offset between user and screen rows.
    ///
    /// §572
    pub n_window: Box<[i32]>,
    /// It has been updated this often.
    ///
    /// §572
    pub window_time: Box<[i32]>,
    /// An array of `black`/`white` transitions.
    ///
    /// §579
    pub row_transition: Box<[u16]>,
    /// The most recent serial number, times `s_scale`.
    ///
    /// §585
    pub serial_no: i32,
    /// Does at least one `independent` variable need scaling?
    ///
    /// §592
    pub fix_needed: bool,
    /// Should we scale coefficients that exceed `coef_bound`?
    ///
    /// §592
    pub watch_coefs: bool,
    /// Location of the constant term and final link.
    ///
    /// §592
    pub dep_final: i32,
    /// Current command set by `get_next`.
    ///
    /// §624
    pub cur_cmd: i32,
    /// Operand of current command.
    ///
    /// §624
    pub cur_mod: i32,
    /// Hash address of current symbol.
    ///
    /// §624
    pub cur_sym: i32,
    /// §628
    pub input_stack: Box<[InStateRecord]>,
    /// First unused location of `input_stack`.
    ///
    /// §628
    pub input_ptr: i32,
    /// Largest value of `input_ptr` when pushing.
    ///
    /// §628
    pub max_in_stack: i32,
    /// The “top” input state.
    ///
    /// §628
    pub cur_input: InStateRecord,
    /// The number of lines in the buffer, less one.
    ///
    /// §631
    pub in_open: i32,
    /// The number of open text files.
    ///
    /// §631
    pub open_parens: i32,
    /// §631
    pub input_file: Box<[TextFile]>,
    /// Current line number in the current source file.
    ///
    /// §631
    pub line: i32,
    /// §631
    pub line_stack: Box<[i32]>,
    /// Token list pointers for parameters.
    ///
    /// §633
    pub param_stack: Box<[u16]>,
    /// First unused entry in `param_stack`.
    ///
    /// §633
    pub param_ptr: i32,
    /// Largest value of `param_ptr`.
    ///
    /// §633
    pub max_param_stack: i32,
    /// Shallowest level shown by `show_context`.
    ///
    /// §634
    pub file_ptr: i32,
    /// Are we scanning at high speed?
    ///
    /// §659
    pub scanner_status: i32,
    /// If so, what else do we need to know, in case an error occurs?
    ///
    /// §659
    pub warning_info: i32,
    /// Should the next `input` be aborted early?
    ///
    /// §680
    pub force_eof: bool,
    /// Hash addresses of ‘`begingroup`’ and ‘`endgroup`’.
    ///
    /// §699
    pub bg_loc: i32,
    /// Hash addresses of ‘`begingroup`’ and ‘`endgroup`’.
    ///
    /// §699
    pub eg_loc: i32,
    /// Top of the condition stack.
    ///
    /// §738
    pub cond_ptr: i32,
    /// Upper bound on `fi_or_else` codes.
    ///
    /// §738
    pub if_limit: i32,
    /// Type of conditional being worked on.
    ///
    /// §738
    pub cur_if: i32,
    /// Line where that conditional began.
    ///
    /// §738
    pub if_line: i32,
    /// Top of the loop-control-node stack.
    ///
    /// §752
    pub loop_ptr: i32,
    /// Name of file just scanned.
    ///
    /// §767
    pub cur_name: i32,
    /// File area just scanned, or `""`.
    ///
    /// §767
    pub cur_area: i32,
    /// File extension just scanned, or `""`.
    ///
    /// §767
    pub cur_ext: i32,
    /// The most recent ‘`>`’ or ‘`:`’, if any.
    ///
    /// §768
    pub area_delimiter: i32,
    /// The relevant ‘`.`’, if any.
    ///
    /// §768
    pub ext_delimiter: i32,
    /// §775
    pub mf_base_default: Box<[u8]>,
    /// Principal file name.
    ///
    /// §782
    pub job_name: i32,
    /// Has the transcript file been opened?
    ///
    /// §782
    pub log_opened: bool,
    /// Full name of the log file.
    ///
    /// §782
    pub log_name: i32,
    /// Default extension for the output file.
    ///
    /// §785
    pub gf_ext: i32,
    /// The generic font output goes here.
    ///
    /// §791
    pub gf_file: PascalFile<u8>,
    /// Full name of the output file.
    ///
    /// §791
    pub output_file_name: i32,
    /// The type of the expression just found.
    ///
    /// §796
    pub cur_type: i32,
    /// The value of the expression just found.
    ///
    /// §796
    pub cur_exp: i32,
    /// Max coefficient magnitude.
    ///
    /// §813
    pub max_c: Box<[i32]>,
    /// Where `p` occurs with `max_c`.
    ///
    /// §813
    pub max_ptr: Box<[u16]>,
    /// Other occurrences of `p`.
    ///
    /// §813
    pub max_link: Box<[u16]>,
    /// Command that wants a variable.
    ///
    /// §821
    pub var_flag: i32,
    /// Current transform coefficients.
    ///
    /// §954
    pub txx: i32,
    /// Current transform coefficients.
    ///
    /// §954
    pub txy: i32,
    /// Current transform coefficients.
    ///
    /// §954
    pub tyx: i32,
    /// Current transform coefficients.
    ///
    /// §954
    pub tyy: i32,
    /// Current transform coefficients.
    ///
    /// §954
    pub tx: i32,
    /// Current transform coefficients.
    ///
    /// §954
    pub ty: i32,
    /// A symbolic token to insert at beginning of job.
    ///
    /// §1077
    pub start_sym: i32,
    /// Has the long `errmessage` help been used?
    ///
    /// §1084
    pub long_help_seen: bool,
    /// The font metric output goes here.
    ///
    /// §1087
    pub tfm_file: PascalFile<u8>,
    /// Full name of the font metric file.
    ///
    /// §1087
    pub metric_file_name: i32,
    /// Smallest and largest character codes shipped out.
    ///
    /// §1096
    pub bc: i32,
    /// Smallest and largest character codes shipped out.
    ///
    /// §1096
    pub ec: i32,
    /// `charwd` values.
    ///
    /// §1096
    pub tfm_width: Box<[i32]>,
    /// `charht` values.
    ///
    /// §1096
    pub tfm_height: Box<[i32]>,
    /// `chardp` values.
    ///
    /// §1096
    pub tfm_depth: Box<[i32]>,
    /// `charic` values.
    ///
    /// §1096
    pub tfm_ital_corr: Box<[i32]>,
    /// Has this code been shipped out?
    ///
    /// §1096
    pub char_exists: Box<[bool]>,
    /// `remainder` category.
    ///
    /// §1096
    pub char_tag: Box<[u8]>,
    /// The `remainder` byte.
    ///
    /// §1096
    pub char_remainder: Box<[u16]>,
    /// Bytes of the `TFM` header, or `-1` if unset.
    ///
    /// §1096
    pub header_byte: Box<[i16]>,
    /// The ligature/kern table.
    ///
    /// §1096
    pub lig_kern: Box<[FourQuarters]>,
    /// The number of ligature/kern steps so far.
    ///
    /// §1096
    pub nl: i32,
    /// Distinct kerning amounts.
    ///
    /// §1096
    pub kern: Box<[i32]>,
    /// The number of distinct kerns so far.
    ///
    /// §1096
    pub nk: i32,
    /// Extensible character recipes.
    ///
    /// §1096
    pub exten: Box<[FourQuarters]>,
    /// The number of extensible characters so far.
    ///
    /// §1096
    pub ne: i32,
    /// `fontdimen` parameters.
    ///
    /// §1096
    pub param: Box<[i32]>,
    /// The largest `fontdimen` parameter specified so far.
    ///
    /// §1096
    pub np: i32,
    /// Sizes of `TFM` subtables.
    ///
    /// §1096
    pub nw: i32,
    /// Sizes of `TFM` subtables.
    ///
    /// §1096
    pub nh: i32,
    /// Sizes of `TFM` subtables.
    ///
    /// §1096
    pub nd: i32,
    /// Sizes of `TFM` subtables.
    ///
    /// §1096
    pub ni: i32,
    /// Local label status.
    ///
    /// §1096
    pub skip_table: Box<[u16]>,
    /// Has there been a lig/kern step in this command yet?
    ///
    /// §1096
    pub lk_started: bool,
    /// Right boundary character.
    ///
    /// §1096
    pub bchar: i32,
    /// Left boundary starting location.
    ///
    /// §1096
    pub bch_label: i32,
    /// Registers used for lig/kern processing.
    ///
    /// §1096
    pub ll: i32,
    /// Registers used for lig/kern processing.
    ///
    /// §1096
    pub lll: i32,
    /// Lig/kern starting addresses.
    ///
    /// §1096
    pub label_loc: Box<[i16]>,
    /// Characters for `label_loc`.
    ///
    /// §1096
    pub label_char: Box<[u8]>,
    /// Highest position occupied in `label_loc`.
    ///
    /// §1096
    pub label_ptr: i32,
    /// Quantity related to `TFM` rounding.
    ///
    /// §1119
    pub perturbation: i32,
    /// The list is this much too long.
    ///
    /// §1119
    pub excess: i32,
    /// Lists of `TFM` dimensions.
    ///
    /// §1125
    pub dimen_head: Box<[u16]>,
    /// Bound on widths, heights, kerns, etc.
    ///
    /// §1130
    pub max_tfm_dimen: i32,
    /// The number of data entries that were out of bounds.
    ///
    /// §1130
    pub tfm_changed: i32,
    /// Bounding rectangle.
    ///
    /// §1149
    pub gf_min_m: i32,
    /// Bounding rectangle.
    ///
    /// §1149
    pub gf_max_m: i32,
    /// Bounding rectangle.
    ///
    /// §1149
    pub gf_min_n: i32,
    /// Bounding rectangle.
    ///
    /// §1149
    pub gf_max_n: i32,
    /// Where the present/next character started/starts.
    ///
    /// §1149
    pub gf_prev_ptr: i32,
    /// The number of characters output so far.
    ///
    /// §1149
    pub total_chars: i32,
    /// Where individual characters started.
    ///
    /// §1149
    pub char_ptr: Box<[i32]>,
    /// Device escapements.
    ///
    /// §1149
    pub gf_dx: Box<[i32]>,
    /// Device escapements.
    ///
    /// §1149
    pub gf_dy: Box<[i32]>,
    /// Buffer for `GF` output.
    ///
    /// §1152
    pub gf_buf: Box<[u8]>,
    /// Half of `gf_buf_size`.
    ///
    /// §1152
    pub half_buf: i32,
    /// End of the current half buffer.
    ///
    /// §1152
    pub gf_limit: i32,
    /// The next available buffer address.
    ///
    /// §1152
    pub gf_ptr: i32,
    /// `gf_buf_size` times the number of times the output buffer has been fully emptied.
    ///
    /// §1152
    pub gf_offset: i32,
    /// Parameters of the next `boc` command.
    ///
    /// §1162
    pub boc_c: i32,
    /// Parameters of the next `boc` command.
    ///
    /// §1162
    pub boc_p: i32,
    /// §1183
    pub base_ident: i32,
    /// For input or output of base information.
    ///
    /// §1188
    pub base_file: PascalFile<MemoryWord>,
    /// A sacrifice of purity for economy.
    ///
    /// §1203
    pub ready_already: i32,
}
impl Mf {
    pub fn new() -> Self {
        Mf {
            output: stdout(),
            bad: 0,
            xord: boxed(256),
            xchr: boxed(256),
            name_of_file: boxed(40),
            name_length: 0,
            buffer: boxed(501),
            first: 0,
            last: 0,
            max_buf_stack: 0,
            term_in: zero(),
            term_out: zero(),
            str_pool: boxed(32001),
            str_start: boxed(2001),
            pool_ptr: 0,
            str_ptr: 0,
            init_pool_ptr: 0,
            init_str_ptr: 0,
            max_pool_ptr: 0,
            max_str_ptr: 0,
            str_ref: boxed(2001),
            pool_file: zero(),
            log_file: zero(),
            selector: 0,
            dig: boxed(23),
            tally: 0,
            term_offset: 0,
            file_offset: 0,
            trick_buf: boxed(73),
            trick_count: 0,
            first_count: 0,
            interaction: 0,
            deletions_allowed: false,
            history: 0,
            error_count: 0,
            help_line: boxed(6),
            help_ptr: 0,
            use_err_help: false,
            err_help: 0,
            interrupt: 0,
            ok_to_interrupt: false,
            arith_error: false,
            two_to_the: boxed(31),
            spec_log: boxed(28),
            spec_atan: boxed(26),
            n_sin: 0,
            n_cos: 0,
            randoms: boxed(55),
            j_random: 0,
            mem: boxed(30001),
            lo_mem_max: 0,
            hi_mem_min: 0,
            var_used: 0,
            dyn_used: 0,
            avail: 0,
            mem_end: 0,
            rover: 0,
            internal: boxed(100),
            int_name: boxed(100),
            int_ptr: 0,
            old_setting: 0,
            sys_time: 0,
            sys_day: 0,
            sys_month: 0,
            sys_year: 0,
            char_class: boxed(256),
            hash_used: 0,
            st_count: 0,
            hash: boxed(2369),
            eqtb: boxed(2369),
            g_pointer: 0,
            big_node_size: boxed(2),
            save_ptr: 0,
            path_tail: 0,
            delta_x: boxed(301),
            delta_y: boxed(301),
            delta: boxed(301),
            psi: boxed(300),
            theta: boxed(301),
            uu: boxed(301),
            vv: boxed(301),
            ww: boxed(301),
            st: 0,
            ct: 0,
            sf: 0,
            cf: 0,
            move_: boxed(5001),
            move_ptr: 0,
            bisect_stack: boxed(786),
            bisect_ptr: 0,
            cur_edges: 0,
            cur_wt: 0,
            trace_x: 0,
            trace_y: 0,
            trace_yy: 0,
            octant: 0,
            cur_x: 0,
            cur_y: 0,
            octant_dir: boxed(8),
            cur_spec: 0,
            turning_number: 0,
            cur_pen: 0,
            cur_path_type: 0,
            max_allowed: 0,
            before: boxed(301),
            after: boxed(301),
            node_to_round: boxed(301),
            cur_rounding_ptr: 0,
            max_rounding_ptr: 0,
            cur_gran: 0,
            octant_number: boxed(8),
            octant_code: boxed(8),
            rev_turns: false,
            y_corr: boxed(8),
            xy_corr: boxed(8),
            z_corr: boxed(8),
            x_corr: boxed(8),
            m0: 0,
            n0: 0,
            m1: 0,
            n1: 0,
            d0: 0,
            d1: 0,
            env_move: boxed(5001),
            tol_step: 0,
            cur_t: 0,
            cur_tt: 0,
            time_to_go: 0,
            max_t: 0,
            delx: 0,
            dely: 0,
            tol: 0,
            uv: 0,
            xy: 0,
            three_l: 0,
            appr_t: 0,
            appr_tt: 0,
            screen_started: false,
            screen_ok: false,
            window_open: boxed(16),
            left_col: boxed(16),
            right_col: boxed(16),
            top_row: boxed(16),
            bot_row: boxed(16),
            m_window: boxed(16),
            n_window: boxed(16),
            window_time: boxed(16),
            row_transition: boxed(769),
            serial_no: 0,
            fix_needed: false,
            watch_coefs: false,
            dep_final: 0,
            cur_cmd: 0,
            cur_mod: 0,
            cur_sym: 0,
            input_stack: boxed(31),
            input_ptr: 0,
            max_in_stack: 0,
            cur_input: zero(),
            in_open: 0,
            open_parens: 0,
            input_file: boxed(6),
            line: 0,
            line_stack: boxed(6),
            param_stack: boxed(151),
            param_ptr: 0,
            max_param_stack: 0,
            file_ptr: 0,
            scanner_status: 0,
            warning_info: 0,
            force_eof: false,
            bg_loc: 0,
            eg_loc: 0,
            cond_ptr: 0,
            if_limit: 0,
            cur_if: 0,
            if_line: 0,
            loop_ptr: 0,
            cur_name: 0,
            cur_area: 0,
            cur_ext: 0,
            area_delimiter: 0,
            ext_delimiter: 0,
            mf_base_default: boxed(18),
            job_name: 0,
            log_opened: false,
            log_name: 0,
            gf_ext: 0,
            gf_file: zero(),
            output_file_name: 0,
            cur_type: 0,
            cur_exp: 0,
            max_c: boxed(2),
            max_ptr: boxed(2),
            max_link: boxed(2),
            var_flag: 0,
            txx: 0,
            txy: 0,
            tyx: 0,
            tyy: 0,
            tx: 0,
            ty: 0,
            start_sym: 0,
            long_help_seen: false,
            tfm_file: zero(),
            metric_file_name: 0,
            bc: 0,
            ec: 0,
            tfm_width: boxed(256),
            tfm_height: boxed(256),
            tfm_depth: boxed(256),
            tfm_ital_corr: boxed(256),
            char_exists: boxed(256),
            char_tag: boxed(256),
            char_remainder: boxed(256),
            header_byte: boxed(100),
            lig_kern: boxed(5001),
            nl: 0,
            kern: boxed(501),
            nk: 0,
            exten: boxed(256),
            ne: 0,
            param: boxed(50),
            np: 0,
            nw: 0,
            nh: 0,
            nd: 0,
            ni: 0,
            skip_table: boxed(256),
            lk_started: false,
            bchar: 0,
            bch_label: 0,
            ll: 0,
            lll: 0,
            label_loc: boxed(257),
            label_char: boxed(256),
            label_ptr: 0,
            perturbation: 0,
            excess: 0,
            dimen_head: boxed(4),
            max_tfm_dimen: 0,
            tfm_changed: 0,
            gf_min_m: 0,
            gf_max_m: 0,
            gf_min_n: 0,
            gf_max_n: 0,
            gf_prev_ptr: 0,
            total_chars: 0,
            char_ptr: boxed(256),
            gf_dx: boxed(256),
            gf_dy: boxed(256),
            gf_buf: boxed(801),
            half_buf: 0,
            gf_limit: 0,
            gf_ptr: 0,
            gf_offset: 0,
            boc_c: 0,
            boc_p: 0,
            base_ident: 0,
            base_file: zero(),
            ready_already: 0,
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
pub mod part_07_arithmetic_with_scaled_numbers;
pub mod part_08_algebraic_and_transcendental_functions;
pub mod part_09_packed_data;
pub mod part_10_dynamic_memory_allocation;
pub mod part_11_memory_layout;
pub mod part_12_the_command_codes;
pub mod part_13_the_hash_table;
pub mod part_14_token_lists;
pub mod part_15_data_structures_for_variables;
pub mod part_16_saving_and_restoring_equivalents;
pub mod part_17_data_structures_for_paths;
pub mod part_18_choosing_control_points;
pub mod part_19_generating_discrete_moves;
pub mod part_20_edge_structures;
pub mod part_21_subdivision_into_octants;
pub mod part_22_filling_a_contour;
pub mod part_23_polygonal_pens;
pub mod part_24_filling_an_envelope;
pub mod part_25_elliptical_pens;
pub mod part_26_direction_and_intersection_times;
pub mod part_27_online_graphic_output;
pub mod part_28_dynamic_linear_equations;
pub mod part_29_dynamic_nonlinear_equations;
pub mod part_30_introduction_to_the_syntactic_routines;
pub mod part_31_input_stacks_and_states;
pub mod part_32_maintaining_the_input_stacks;
pub mod part_33_getting_the_next_token;
pub mod part_34_scanning_macro_definitions;
pub mod part_35_expanding_the_next_token;
pub mod part_36_conditional_processing;
pub mod part_37_iterations;
pub mod part_38_file_names;
pub mod part_39_introduction_to_the_parsing_routines;
pub mod part_40_parsing_primary_expressions;
pub mod part_41_parsing_secondary_and_higher_expressions;
pub mod part_42_doing_the_operations;
pub mod part_43_statements_and_commands;
pub mod part_44_commands;
pub mod part_45_font_metric_data;
pub mod part_46_generic_font_file_format;
pub mod part_47_shipping_characters_out;
pub mod part_48_dumping_and_undumping_the_tables;
pub mod part_49_the_main_program;
pub mod part_50_debugging;
pub mod part_51_system_dependent_changes;
pub mod part_52_index;

/// `mf [FIRST LINE]`
fn main() {
    let mut mf = Mf::new();
    mf.pool_file.bind_bytes(POOL);
    let line = std::env::args().skip(1).collect::<Vec<_>>().join(" ");
    if !line.is_empty() {
        mf.term_in.bind_bytes((line + "\n").into_bytes());
    }
    run(&mut mf, Mf::main_program, Mf::entry);
    if mf.term_offset > 0 {
        println!();
    }
    // Leaving this way runs no destructors, and the files are closed by theirs.
    let failed = mf.history > WARNING_ISSUED;
    drop(mf);
    std::process::exit(failed.into());
}
