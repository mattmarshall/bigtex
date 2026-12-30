//! The string pool.
//!
//! Methods of [`Mf`]:
//!
//! - [`make_string`](crate::Mf::make_string): Current string enters the pool.
//! - [`str_eq_buf`](crate::Mf::str_eq_buf): Test equality of strings.
//! - [`get_strings_started`](crate::Mf::get_strings_started): Initializes the string pool, but returns `false` if something goes wrong.
//!
//! # String handling
//!
//! Part 4 of the book, §37 to §53.
//!
//! ## §37
//!
//! Symbolic token names and diagnostic messages are variable-length strings
//! of eight-bit characters. Since Pascal does not have a well-developed string
//! mechanism, METAFONT does all of its string processing by homegrown methods.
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
//! single character ‘`.`’ ; but some ASCII codes have no standard visible
//! representation, and METAFONT may need to be able to print an arbitrary
//! ASCII character, so the first 256 strings are used to specify exactly what
//! should be printed for each of the 256 possibilities.
//!
//! Elements of the [`str_pool`] array must be ASCII codes that can actually be
//! printed; i.e., they must have an [`xchr`] equivalent in the local
//! character set. (This restriction applies only to preloaded strings,
//! not to those generated dynamically by the user.)
//!
//! Some Pascal compilers won’t pack integers into a single byte unless the
//! integers lie in the range `-128..127`. To accommodate such systems
//! we access the string pool only via macros that can easily be redefined.
//!
//! ## §39
//!
//! Several of the elementary string operations are performed using `WEB`
//! macros instead of Pascal procedures, because many of the
//! operations are done quite frequently and we want to avoid the
//! overhead of procedure calls. For example, here is
//! a simple macro that computes the length of a string.
//!
//! ## §40
//!
//! The length of the current string is called [`cur_length`]:
//!
//! ## §41
//!
//! Strings are created by appending character codes to [`str_pool`].
//! The `append_char` macro, defined here, does not check to see if the
//! value of [`pool_ptr`] has gotten too high; this test is supposed to be
//! made before `append_char` is used.
//!
//! To test if there is room to append `l` more characters to [`str_pool`],
//! we shall write `str_room(l)`, which aborts METAFONT and gives an
//! apologetic error message if there isn’t enough room.
//!
//! ## §42
//!
//! METAFONT’s string expressions are implemented in a brute-force way: Every
//! new string or substring that is needed is simply copied into the string pool.
//!
//! Such a scheme can be justified because string expressions aren’t a big
//! deal in METAFONT applications; strings rarely need to be saved from one
//! statement to the next. But it would waste space needlessly if we didn’t
//! try to reclaim the space of strings that are going to be used only once.
//!
//! Therefore a simple reference count mechanism is provided: If there are
//! no references to a certain string from elsewhere in the program, and
//! if there are no references to any strings created subsequent to it,
//! then the string space will be reclaimed.
//!
//! The number of references to string number `s` will be `str_ref[s]`. The
//! special value `str_ref[s]=max_str_ref=127` is used to denote an unknown
//! positive number of references; such strings will never be recycled. If
//! a string is ever referred to more than 126 times, simultaneously, we
//! put it in this category. Hence a single byte suffices to store each [`str_ref`].
//!
//! ## §49
//!
//! The first 128 strings will contain 95 standard ASCII characters, and the
//! other 33 characters will be printed in three-symbol form like ‘`^^A`’
//! unless a system-dependent change is made here. Installations that have
//! an extended character set, where for example `xchr[0o32]=`,
//! would like string 0o32 to be the single character 0o32 instead of the
//! three characters 0o136, 0o136, 0o132 (`^^Z`). On the other hand,
//! even people with an extended character set will want to represent string
//! 0o15 by `^^M`, since 0o15 is ASCII’s “carriage return” code; the idea is
//! to produce visible strings instead of tabs or line-feeds or carriage-returns
//! or bell-rings or characters that are treated anomalously in text files.
//!
//! Unprintable characters of codes 128–255 are, similarly, rendered
//! `^^80`–`^^ff`.
//!
//! The boolean expression defined here should be `true` unless METAFONT internal
//! code number `k` corresponds to a non-troublesome visible symbol in the
//! local character set.
//! If character `k` cannot be printed, and `k<0o200`, then character `k+0o100` or
//! `k-0o100` must be printable; moreover, ASCII codes
//! `[0o60..0o71, 0o136, 0o141..0o146]`
//! must be printable.
//!
//! ## §50
//!
//! When the `WEB` system program called `TANGLE` processes the `MF.WEB`
//! description that you are now reading, it outputs the Pascal program
//! `MF.PAS` and also a string pool file called `MF.POOL`. The `INIMF`
//! program reads the latter file, where each string appears as a two-digit decimal
//! length followed by the string itself, and the information is recorded in
//! METAFONT’s string memory.
//!
//! ## §53
//!
//! The `WEB` operation `@$` denotes the value that should be at the
//! end of this `MF.POOL` file; any other value means that the wrong pool
//! file has been loaded.
//!
//! [`cur_length`]: crate::strings::StringPool::cur_length
//! [`pool_ptr`]: field@crate::strings::StringPool::pool_ptr
//! [`str_pool`]: field@crate::strings::StringPool::str_pool
//! [`str_ptr`]: field@crate::strings::StringPool::str_ptr
//! [`str_ref`]: field@crate::strings::StringPool::str_ref
//! [`str_start`]: field@crate::strings::StringPool::str_start
//! [`xchr`]: field@crate::strings::chars::Chars::xchr

use crate::Mf;
use crate::config::{MAX_STRINGS, POOL_NAME, POOL_SIZE, STRING_VACANCIES};
use crate::input::files::a_close;
use pascal_rt::{TextFile, boxed, index, set_text, take, zero};

pub mod chars;

pub const POOL: &[u8] = b"11buffer size\n09pool size\n17number of strings\n03???\n28End of file on the terminal!\n02! \n42(That makes 100 errors; please try again.)\n02? \n22You want to edit file \n09 at line \n60Type <return> to proceed, S to scroll future error messages,\n44R to run without stopping, Q to run quietly,\n23I to insert something, \n20E to edit your file,\n561 or ... or 9 to ignore the next 1 to 9 tokens of input,\n22H for help, X to quit.\n13OK, entering \n09batchmode\n11nonstopmode\n10scrollmode\n03...\n07insert>\n44I have just deleted some text, as you asked.\n48You can now delete more, or insert, or whatever.\n50Sorry, I don't know how to help in this situation.\n36Maybe you should try asking a human?\n42Sorry, I already gave what help I could...\n59An error might have occurred before I noticed any problems.\n45``If all else fails, read the instructions.''\n00\n14Emergency stop\n35METAFONT capacity exceeded, sorry [\n44If you really absolutely need more capacity,\n35you can ask a wizard to enlarge me.\n19This can't happen (\n59I'm broken. Please show this to someone who can fix can fix\n35I can't go on meeting you like this\n55One of your faux pas seems to have wounded me deeply...\n59in fact, I'm barely conscious. Please fix it and try again.\n12Interruption\n09You rang?\n56Try to insert an instruction for me (e.g., `I show x;'),\n43unless you just want to quit by typing `X'.\n09Missing `\n19' has been inserted\n19Arithmetic overflow\n59Uh, oh. A little while ago one of the quantities that I was\n59computing got too large, so I'm afraid your answers will be\n55somewhat askew. You'll probably have to adopt different\n54tactics next time. But I shall try to carry on anyway.\n15Square root of \n23 has been replaced by 0\n52Since I don't take square roots of negative numbers,\n52I'm zeroing this one. Proceed, with fingers crossed.\n24Pythagorean subtraction \n03+-+\n13Logarithm of \n48Since I don't take logs of non-positive numbers,\n27angle(0,0) is taken as zero\n54The `angle' between two identical points is undefined.\n16main memory size\n24AVAIL list clobbered at \n31Double-AVAIL list clobbered at \n24Doubly free location at \n12Bad flag at \n14New busy locs:\n05LINK(\n05INFO(\n07vacuous\n07boolean\n15unknown boolean\n06string\n14unknown string\n03pen\n11unknown pen\n10future pen\n04path\n12unknown path\n07picture\n15unknown picture\n09transform\n04pair\n13known numeric\n09dependent\n15proto-dependent\n07numeric\n11independent\n10token list\n10structured\n16unsuffixed macro\n14suffixed macro\n09undefined\n04true\n05false\n11nullpicture\n07nullpen\n07jobname\n10readstring\n09pencircle\n13normaldeviate\n03odd\n05known\n07unknown\n03not\n07decimal\n07reverse\n08makepath\n07makepen\n11totalweight\n03oct\n03hex\n05ASCII\n04char\n06length\n13turningnumber\n05xpart\n05ypart\n06xxpart\n06xypart\n06yxpart\n06yypart\n04sqrt\n04mexp\n04mlog\n04sind\n04cosd\n05floor\n14uniformdeviate\n10charexists\n05angle\n05cycle\n02++\n02or\n03and\n02<=\n02>=\n02<>\n07rotated\n07slanted\n06scaled\n07shifted\n11transformed\n07xscaled\n07yscaled\n07zscaled\n17intersectiontimes\n09substring\n07subpath\n13directiontime\n05point\n10precontrol\n11postcontrol\n09penoffset\n02..\n13tracingtitles\n16tracingequations\n15tracingcapsules\n14tracingchoices\n12tracingspecs\n11tracingpens\n15tracingcommands\n15tracingrestores\n13tracingmacros\n12tracingedges\n13tracingoutput\n12tracingstats\n13tracingonline\n04year\n05month\n03day\n04time\n08charcode\n07charext\n06charwd\n06charht\n06chardp\n06charic\n06chardx\n06chardy\n10designsize\n04hppp\n04vppp\n07xoffset\n07yoffset\n07pausing\n12showstopping\n10fontmaking\n08proofing\n09smoothing\n12autorounding\n11granularity\n06fillin\n12turningcheck\n12warningcheck\n12boundarychar\n14a bad variable\n02fi\n08endgroup\n06enddef\n06endfor\n13 INACCESSIBLE\n09hash size\n06EQUIV(\n02::\n03||:\n02:=\n05addto\n02at\n07atleast\n10begingroup\n08controls\n04cull\n04curl\n10delimiters\n07display\n08everyjob\n06exitif\n11expandafter\n04from\n08inwindow\n07interim\n03let\n11newinternal\n02of\n10openwindow\n10randomseed\n04save\n10scantokens\n07shipout\n06skipto\n04step\n03str\n07tension\n02to\n05until\n05token\n05 ETC.\n10 CLOBBERED\n11 IMPOSSIBLE\n12 NONEXISTENT\n04 BAD\n02[]\n05(EXPR\n07(SUFFIX\n05(TEXT\n02->\n03>->\n08<expr>->\n19<expr>of<primary>->\n10<suffix>->\n08<text>->\n07(SAVED)\n03var\n02xx\n02xy\n02yx\n02yy\n08%CAPSULE\n05part \n06struct\n11{restoring \n04Path\n07{open?}\n10..control?\n03 ..\n06{curl \n10..tension \n05 and \n11..controls \n02??\n16, before choices\n15, after choices\n23Some number got too big\n46The path that I just computed is out of range.\n53So it will probably look funny. Proceed, for a laugh.\n09path size\n14Edge structure\n04row \n02 |\n31Scaled picture would be too big\n50I can't yscale the picture as requested---it would\n45make some coordinates too large or too small.\n42Proceed, and I'll omit the transformation.\n50I can't xscale the picture as requested---it would\n15move table size\n13Tracing edges\n09 (weight \n21(No new edges added.)\n10Cycle spec\n24 % beginning in octant `\n19% entering octant `\n08 & cycle\n03ENE\n03NNE\n03NNW\n03WNW\n03WSW\n03SSW\n03SSE\n03ESE\n14   ..controls \n11 % segment \n02 (\n33, before subdivision into octants\n19, after subdivision\n43, after subdivision and double autorounding\n36, after subdivision and autorounding\n18Curve out of range\n56At least one of the coordinates in the path I'm about to\n56digitize was really huge (potentially bigger than 4095).\n40So I've cut it back to the maximum size.\n41The results will probably be pretty wild.\n19rounding table size\n11Pen polygon\n09 .. cycle\n04 .. \n16 (newly created)\n13Pen too large\n59The cycle you specified has a coordinate of 4095.5 or more.\n55So I've replaced it by the trivial path `(0,0)..cycle'.\n24Pen cycle must be convex\n59The cycle you specified either has consecutive equal points\n54or turns right or turns through more than 360 degrees.\n16pen polygon size\n09@ Octant \n07 offset\n08), from \n04 to \n23@ retrograde line from \n18@ transition line \n07, from \n21independent variables\n03dep\n02*4\n20Value is too large (\n53The equation I just processed has given some variable\n54a value of 4096 or more. Continue and I'll try to cope\n47with that big value; but it might be dangerous.\n47(Set warningcheck:=0 to suppress this message.)\n05#### \n03## \n15Bad PREVDEP at \n16Out of order at \n18Redundant equation\n43I already knew that this equation was true.\n50But perhaps no harm has been done; let's continue.\n23[unknown command code!]\n03<*>\n08<insert>\n12<scantokens>\n02l.\n10<forever> \n11<argument> \n16<recently read> \n19<to be read again> \n16<inserted text> \n05<for(\n03)> \n16input stack size\n17text input levels\n08endinput\n47Incomplete if; all text was ignored after line \n51A forbidden `outer' token occurred in skipped text.\n58This kind of error happens when you say `if...' and forget\n57the matching `fi'. I've inserted a `fi'; this might work.\n53The file ended while I was skipping conditional text.\n10File ended\n21Forbidden token found\n16 while scanning \n41I suspect you have forgotten an `enddef',\n52causing me to read past where you wanted me to stop.\n49I'll try to recover; but if the error is serious,\n51you'd better type `E' or `X' now and fix your file.\n27to the end of the statement\n42A previous error seems to have propagated,\n15a text argument\n45It seems that a right delimiter was left out,\n18the definition of \n14the text of a \n05 loop\n41I suspect you have forgotten an `endfor',\n08Runaway \n05text?\n11definition?\n05loop?\n39Text line contains an invalid character\n53A funny symbol that I can't read has just been input.\n48Continue, and I'll forget that it ever happened.\n40Incomplete string token has been flushed\n53Strings should finish on the same line as they began.\n50I've deleted the partial string; you might want to\n48insert another by typing, e.g., `I\"new string\"'.\n32Enormous number has been reduced\n52I can't handle numbers bigger than about 4095.99998;\n53so I've changed your constant to that maximum amount.\n36(Please type a command or say `end')\n37*** (job aborted, no legal end found)\n02=>\n03def\n06vardef\n10primarydef\n12secondarydef\n11tertiarydef\n03for\n11forsuffixes\n07forever\n05quote\n02#@\n02@#\n31Missing symbolic token inserted\n52Sorry: You can't redefine a number, string, or expr.\n49I've inserted an inaccessible symbol so that your\n60definition will be completed without mixing me up too badly.\n51Sorry: You can't redefine my error-recovery tokens.\n50The next thing in this `def' should have been `=',\n54because I've already looked at the definition heading.\n49But don't worry; I'll pretend that an equals sign\n45was present. Everything from here to `enddef'\n43will be the replacement text of this macro.\n04expr\n06suffix\n04text\n07primary\n09secondary\n08tertiary\n41This variable already starts with a macro\n44After `vardef a' you can't say `vardef a.b'.\n40So I'll have to discard this definition.\n46Missing parameter type; `expr' will be assumed\n52You should've had `expr' or `suffix' or `text' here.\n20parameter stack size\n14Extra `endfor'\n40I'm not currently working on a for loop,\n40so I had better not try to end anything.\n05input\n09Lost loop\n53I'm confused; after exiting from a loop, I still seem\n53to want to repeat it. I'll try to forget the problem.\n22No loop is in progress\n51Why say `exitif' when there's nothing to exit from?\n58After `exitif <boolean expr>' I expect to see a semicolon.\n35I shall pretend that one was there.\n20*** (loop confusion)\n12Not a string\n41I'm going to flush this expression, since\n48scantokens should be followed by a known string.\n03)<-\n22Too many arguments to \n11  Missing `\n52I'm going to assume that the comma I just read was a\n57right delimiter, and then I'll begin expanding the macro.\n55You might want to delete some tokens before continuing.\n20Missing argument to \n48That macro has more parameters than you thought.\n54I'll continue by pretending that each missing argument\n23is either zero or null.\n54I've finished reading a macro argument and am about to\n56read another; the arguments weren't delimited correctly.\n51I've gotten to the end of the macro parameter list.\n05 for \n57I've got the first argument; will look now for the other.\n02if\n04else\n06elseif\n49There should've been a colon after the condition.\n06{true}\n07{false}\n06Extra \n43I'm ignoring this; it doesn't match any if.\n09Improper \n38When you say `for x=a step b until c',\n43the initial value `a' and the step size `b'\n55and the final value `c' must have known numeric values.\n57The next thing in this loop should have been `=' or `:='.\n47was present, and I'll look for the values next.\n51The next thing in this loop should have been a `:'.\n41So I'll pretend that a colon was present;\n50everything from here to `endfor' will be iterated.\n07 ENDFOR\n12{loop value=\n13initial value\n09step size\n47I assume you meant to say `until' after `step'.\n48So I'll look for the final value and colon next.\n11final value\n09MFinputs:\n05.base\n15input file name\n19I can't find file `\n23I can't write on file `\n02'.\n03.mf\n20Please type another \n45*** (job aborted, file error in nonstop mode)\n02: \n05mfput\n04.log\n02**\n20transcript file name\n02  \n20file name for output\n37File names can't appear within macros\n46Sorry...I've converted what follows to tokens,\n37possibly garbaging the name you gave.\n51Please delete the tokens and insert the name again.\n03exp\n26 (see the transcript file)\n13 (future pen)\n10linearform\n03>> \n07recycle\n04### \n03 = \n09A primary\n30 expression can't begin with `\n58I'm afraid I need some sort of value in order to continue,\n49so I've tentatively inserted `0'. You may want to\n43delete this zero and insert something else;\n50see Chapter 27 of The METAFONTbook for an example.\n39Nonnumeric ypart has been replaced by 0\n48I thought you were giving me a pair `(x,y)'; but\n50after finding a nice xpart `x' I found a ypart `y'\n54that isn't of numeric type. So I've changed y to zero.\n59(The y that I didn't like appears above the error message.)\n22A group begun on line \n12 never ended\n56I saw a `begingroup' back there that hasn't been matched\n47by `endgroup'. So I've inserted `endgroup' now.\n16Division by zero\n43I'll pretend that you meant to divide by 1.\n44Improper subscript has been replaced by zero\n54A bracketed subscript must have a known numeric value;\n59unfortunately, what I found was the value that appears just\n55above this error message. So I'll try a zero subscript.\n09Variable \n21 has been obliterated\n54It seems you did a nasty thing---probably by accident,\n46but nevertheless you nearly hornswoggled me...\n50While I was evaluating the right-hand side of this\n51command, something happened, and the left-hand side\n52is no longer a variable! So I won't change anything.\n51While I was evaluating the suffix of this variable,\n55something was redefined, and it's no longer a variable!\n59In order to get back on my feet, I've inserted `0' instead.\n04copy\n47I've scanned an expression of the form `a[b,c',\n41so a right bracket should have come next.\n51I've seen a `[' and a subscript value, in a suffix,\n11A secondary\n10A tertiary\n24Pen path must be a cycle\n39I can't make a pen from the given path.\n02An\n49Undefined coordinates have been replaced by (0,0)\n49I need x and y numbers for this part of the path.\n42The value I found (see above) was no good;\n48so I'll try to keep going by using zero instead.\n45(Chapter 27 of The METAFONTbook explains that\n36you might want to type `I ???' now.)\n45Undefined x coordinate has been replaced by 0\n51I need a `known' x value for this part of the path.\n45Undefined y coordinate has been replaced by 0\n51I need a `known' y value for this part of the path.\n49I've scanned a direction spec for part of a path,\n39so a right brace should have come next.\n36Improper curl has been replaced by 1\n43A curl must be a known, nonnegative number.\n46I've got the x coordinate of a path direction;\n36will look for the y coordinate next.\n45A path join command should end with two dots.\n34Improper tension has been set to 1\n53The expression above should have been a number >=3/4.\n46Paths don't touch; `&' will be changed to `..'\n48When you join paths `p&q', the ending point of p\n49must be exactly equal to the starting point of q.\n53So I'm going to pretend that you said `p..q' instead.\n46Undefined condition will be treated as `false'\n53The expression shown above should have had a definite\n48true-or-false value. I'm changing it to `false'.\n40*** (cannot readstring in nonstop modes)\n12unknown pair\n15unknown numeric\n17Not implemented: \n59I'm afraid I don't know how to apply that operation to that\n53particular type. Continue, and I'll simply return the\n54argument (shown above) as the result of the operation.\n02)}\n30String contains illegal digits\n55I zeroed out characters that weren't in the range 0..7.\n48I zeroed out characters that weren't hex digits.\n18Number too large (\n57I have trouble with numbers greater than 4095; watch out.\n58combination of types. Continue, and I'll return the second\n52argument (see above) as the result of the operation.\n02{(\n49The quantities shown above have not been equated.\n60Oh dear. I can't decide if the expression above is positive,\n59negative, or zero. So this comparison test won't be `true'.\n41Unknown relation will be considered false\n03)*(\n58You're trying to divide the quantity shown above the error\n55message by zero. I'm going to divide it by one instead.\n32Improper transformation argument\n46The expression shown above has the wrong type,\n39so I can't transform anything using it.\n37Transform components aren't all known\n56I'm unable to apply a partially specified transformation\n42except to a fully known pair or transform.\n31That transformation is too hard\n49I can apply complicated transformations to paths,\n49but I can only do integer operations on pictures.\n16Too far to shift\n49I can't shift the picture as requested---it would\n30A statement can't begin with `\n51I was looking for the beginning of a new statement.\n58If you just proceed without changing anything, I'll ignore\n56everything up to the next `;'. Please insert a semicolon\n58now in front of anything that you don't want me to delete.\n52(See Chapter 27 of The METAFONTbook for an example.)\n28Extra tokens will be flushed\n59I've just read as much of that statement as I could fathom,\n59so a semicolon should have been next. It's very puzzling...\n53but I'll try to get myself back together, by ignoring\n19Isolated expression\n40I couldn't find an `=' or `:=' after the\n50expression that is shown above this error message,\n44so I guess I'll just ignore it and carry on.\n36Improper `:=' will be changed to `='\n54I didn't find a variable name at the left of the `:=',\n50so I'm going to pretend that you said `=' instead.\n03)=(\n19Internal quantity `\n28' must receive a known value\n56I can't set an internal quantity to anything but a known\n54numeric value, so I'll have to ignore this assignment.\n30Equation cannot be performed (\n58I'm sorry, but I don't know how to make such things equal.\n55(See the two expressions just above the error message.)\n34Redundant or inconsistent equation\n56An equation between already-known quantities can't help.\n50But don't worry; continue and I'll just ignore it.\n21Inconsistent equation\n58The equation I just read contradicts what was said before.\n09 (off by \n48Declared variable conflicts with previous vardef\n56You can't use, e.g., `numeric foo[]' after `vardef foo'.\n51Proceed, and I'll ignore the illegal redeclaration.\n51Illegal suffix of declared variable will be flushed\n50Variables in declarations must consist entirely of\n46names and collective subscripts, e.g., `x[]a'.\n57Are you trying to use a reserved word in a variable name?\n43I'm going to discard the junk I found here,\n51up to the next comma or the end of the declaration.\n49Explicit subscripts like `x15a' aren't permitted.\n16Extra `endgroup'\n44I'm not currently working on a `begingroup',\n03end\n04dump\n46Always say `randomseed:=<numeric expression>'.\n29Unknown value will be ignored\n48Your expression was too random for me to handle,\n43so I won't change the random seed just now.\n13{randomseed:=\n13errorstopmode\n05inner\n05outer\n55I found no right delimiter to match a left one. So I've\n56put one in, behind the scenes; this may fix the problem.\n11The token `\n32' is no longer a right delimiter\n48Strange: This token has lost its former meaning!\n44I'll read it as a right delimiter this time;\n43but watch out, I'll probably miss it later.\n10(%CAPSULE)\n28' isn't an internal quantity\n55Something like `tracingonline' should follow `interim'.\n46You should have said `let symbol = something'.\n55was present. The next token I read will be `something'.\n19number of internals\n09showtoken\n09showstats\n04show\n12showvariable\n16showdependencies\n02> \n08(outer) \n03lef\n04righ\n25t delimiter that matches \n03tag\n08variable\n06macro:\n09'd macro:\n17[repeat the loop]\n13Memory usage \n17 still untouched)\n13String usage \n07=macro:\n02OK\n56This isn't an error message; I'm just showing something.\n07contour\n10doublepath\n04also\n07withpen\n10withweight\n08dropping\n07keeping\n13Improper type\n54Next time say `withweight <known numeric expression>';\n55I'll ignore the bad `with' clause and look for another.\n47Next time say `withpen <known pen expression>';\n40Weight must be -3, -2, -1, +1, +2, or +3\n20 is the wrong type (\n45I was looking for a \"known\" picture variable.\n37So I'll not change anything just now.\n23Not a suitable variable\n61At this point I needed to see the name of a picture variable.\n58(Or perhaps you have indeed presented me with one; I might\n59have missed it, if it wasn't followed by the proper token.)\n16Improper `addto'\n54This expression should have specified a known picture.\n46This expression should have been a known path.\n11Not a cycle\n58That contour should have ended with `..cycle' or `&cycle'.\n37Strange path (turning number is zero)\n43Backwards path (turning number is negative)\n53The path doesn't have a counterclockwise orientation,\n41so I'll probably have trouble drawing it.\n51(See Chapter 27 of The METAFONTbook for more help.)\n17Bad window number\n42It should be the number of an open window.\n21Improper `openwindow'\n52Say `openwindow k from (r0,c0) to (r1,c1) at (x,y)',\n57where all quantities are known and k is between 0 and 15.\n19Bad culling amounts\n44Always cull by known amounts that exclude 0.\n07message\n10errmessage\n07errhelp\n46A message should be a known string expression.\n32(That was another `errmessage'.)\n51This error message was generated by an `errmessage'\n43command, so I can't give any explicit help.\n51Pretend that you're Miss Marple: Examine all clues,\n41and deduce the truth by inspired guesses.\n09Enormous \n17 has been reduced\n48Font metric dimensions must be less than 2048pt.\n08charlist\n08ligtable\n10extensible\n10headerbyte\n09fontdimen\n35Invalid code has been replaced by 0\n54I was looking for a number between 0 and 255, or for a\n55string of length 1. Didn't find it; will use 0 instead.\n10Character \n02||\n05code \n12 is already \n13in a ligtable\n13in a charlist\n51It's not legal to label a character more than once.\n17Improper location\n43I was looking for a known, positive number.\n50For safety's sake I'll ignore the present command.\n57A colon should follow a headerbyte or fontdimen location.\n21Illegal ligtable step\n38I was looking for `=:' or `kern' here.\n13ligtable size\n02=:\n03=:|\n04=:|>\n03|=:\n04|=:>\n04|=:|\n05|=:|>\n06|=:|>>\n04kern\n15Too far to skip\n57At most 127 lig/kern steps can separate skipto1 from 1::.\n13Improper kern\n51The amount of kern should be a known numeric value.\n39I'm processing `extensible c: t,m,b,r'.\n23Improper font parameter\n06(some \n41 values had to be adjusted by as much as \n03pt)\n47(illegal design size has been changed to 128pt)\n04.tfm\n26file name for font metrics\n24Font metrics written on \n13(local label \n15:: was missing)\n24(a font metric dimension\n23 font metric dimensions\n21 had to be decreased)\n17 METAFONT output \n03.gf\n02gf\n19 (just shipped out)\n51(There's unbounded black in character shipped out!)\n07special\n10numspecial\n21Unsuitable expression\n59The expression shown above has the wrong type to be output.\n06title \n18Output written on \n10 character\n02, \n08 bytes).\n08 (INIMF)\n25 strings of total length \n43 memory locations dumped; current usage is \n16 symbolic tokens\n17 (preloaded base=\n14base file name\n26Beginning to dump on file \n22Transcript written on \n02 )\n19(end occurred when \n09 on line \n16 was incomplete)\n52(see the transcript file for additional information)\n33(dump is performed only by INIMF)\n21debug # (-1 to exit):\n*461259239\n";

/// “infinite” number of references.
///
/// §42
pub const MAX_STR_REF: i32 = 127;

/// For variables that point into `str_pool`.
///
/// §37
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PoolPointer(pub i32);

index!(PoolPointer);

/// The string pool.
pub struct StringPool {
    /// The characters.
    ///
    /// §38
    pub str_pool: Box<[u8]>,
    /// The starting pointers.
    ///
    /// §38
    pub str_start: Box<[u16]>,
    /// First unused position in [`str_pool`].
    ///
    /// §38
    ///
    /// [`str_pool`]: field@crate::strings::StringPool::str_pool
    pub pool_ptr: PoolPointer,
    /// Number of the current string being created.
    ///
    /// §38
    pub str_ptr: i32,
    /// The starting value of [`pool_ptr`].
    ///
    /// §38
    ///
    /// [`pool_ptr`]: field@crate::strings::StringPool::pool_ptr
    pub init_pool_ptr: PoolPointer,
    /// The starting value of [`str_ptr`].
    ///
    /// §38
    ///
    /// [`str_ptr`]: field@crate::strings::StringPool::str_ptr
    pub init_str_ptr: i32,
    /// The maximum so far of [`pool_ptr`].
    ///
    /// §38
    ///
    /// [`pool_ptr`]: field@crate::strings::StringPool::pool_ptr
    pub max_pool_ptr: PoolPointer,
    /// The maximum so far of [`str_ptr`].
    ///
    /// §38
    ///
    /// [`str_ptr`]: field@crate::strings::StringPool::str_ptr
    pub max_str_ptr: i32,
    /// §42
    pub str_ref: Box<[u8]>,
    /// The string-pool file output by `TANGLE`.
    ///
    /// §50
    pub pool_file: TextFile,
}

impl Default for StringPool {
    fn default() -> Self {
        StringPool {
            str_pool: boxed(32001),
            str_start: boxed(2001),
            pool_ptr: PoolPointer(0),
            str_ptr: 0,
            init_pool_ptr: PoolPointer(0),
            init_str_ptr: 0,
            max_pool_ptr: PoolPointer(0),
            max_str_ptr: 0,
            str_ref: boxed(2001),
            pool_file: zero(),
        }
    }
}

impl StringPool {
    /// The number of characters in string number \#.
    ///
    /// §39
    pub fn length(&self, p: i32) -> i32 {
        PoolPointer(self.str_start[(p + 1) as usize] as i32)
            - PoolPointer(self.str_start[p as usize] as i32)
    }

    /// §40
    pub fn cur_length(&self) -> i32 {
        self.pool_ptr - PoolPointer(self.str_start[self.str_ptr as usize] as i32)
    }

    /// Here’s what we do when a string reference disappears:
    ///
    /// §43
    pub fn flush_string(&mut self, mut s: i32) {
        if s < self.str_ptr - 1 {
            self.str_ref[s as usize] = 0;
        } else {
            loop {
                self.str_ptr -= 1;
                if self.str_ref[(self.str_ptr - 1) as usize] as i32 != 0 {
                    break;
                }
            };
        };
        self.pool_ptr = PoolPointer(self.str_start[self.str_ptr as usize] as i32);
    }

    /// Test equality of strings.
    ///
    /// Here is a similar routine, but it compares two strings in the string pool,
    /// and it does not assume that they have the same length. If the first string
    /// is lexicographically greater than, less than, or equal to the second,
    /// the result is respectively positive, negative, or zero.
    ///
    /// §46
    pub fn str_vs_str(&mut self, mut s: i32, mut t: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut j: PoolPointer = PoolPointer(0);
        let mut k: PoolPointer = PoolPointer(0);
        let mut ls: i32 = 0;
        let mut lt: i32 = 0;
        let mut l: i32 = 0;
        ls = self.length(s);
        lt = self.length(t);
        if ls <= lt {
            l = ls;
        } else {
            l = lt;
        };
        j = PoolPointer(self.str_start[s as usize] as i32);
        k = PoolPointer(self.str_start[t as usize] as i32);
        while l > 0 {
            if self.str_pool[j.index()] as i32 != self.str_pool[k.index()] as i32 {
                ret = self.str_pool[j.index()] as i32 - self.str_pool[k.index()] as i32;
                return ret;
            }
            j += 1;
            k += 1;
            l -= 1;
        }
        ret = ls - lt;
        ret
    }
}

/// # The string pool
///
/// See [`strings`](crate::strings).
impl Mf {
    /// Current string enters the pool.
    ///
    /// Once a sequence of characters has been appended to [`str_pool`], it
    /// officially becomes a string when the function `make_string` is called.
    /// This function returns the identification number of the new string as its
    /// value.
    ///
    /// §44
    ///
    /// [`str_pool`]: field@crate::strings::StringPool::str_pool
    pub fn make_string(&mut self) -> i32 {
        let mut ret: i32 = 0;
        if self.strings.str_ptr == self.strings.max_str_ptr {
            if self.strings.str_ptr == MAX_STRINGS {
                self.overflow(258, MAX_STRINGS - self.strings.init_str_ptr);
            }
            self.strings.max_str_ptr += 1;
        }
        self.strings.str_ref[self.strings.str_ptr as usize] = 1;
        self.strings.str_ptr += 1;
        self.strings.str_start[self.strings.str_ptr as usize] = self.strings.pool_ptr.0
            as u16;
        ret = self.strings.str_ptr - 1;
        ret
    }

    /// Test equality of strings.
    ///
    /// The following subroutine compares string `s` with another string of the
    /// same length that appears in [`buffer`] starting at position `k`;
    /// the result is `true` if and only if the strings are equal.
    ///
    /// §45
    ///
    /// [`buffer`]: field@crate::input::Input::buffer
    pub fn str_eq_buf(&mut self, mut s: i32, mut k: i32) -> bool {
        let mut ret: bool = false;
        let mut j: PoolPointer = PoolPointer(0);
        let mut result: bool = false;
        'l45: {
            j = PoolPointer(self.strings.str_start[s as usize] as i32);
            while j < PoolPointer(self.strings.str_start[(s + 1) as usize] as i32) {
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
    /// and [`str_ptr`] are computed by the `INIMF` program, based in part
    /// on the information that `WEB` has output while processing METAFONT.
    ///
    /// §47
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
        let mut g: i32 = 0;
        let mut a: i32 = 0;
        let mut c: bool = false;
        self.strings.pool_ptr = PoolPointer(0);
        self.strings.str_ptr = 0;
        self.strings.max_pool_ptr = PoolPointer(0);
        self.strings.max_str_ptr = 0;
        self.strings.str_start[0] = 0;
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
            self.strings.str_ref[g as usize] = MAX_STR_REF as u8;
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
                    self.input.term_out.write_text(b"! MF.POOL has no check sum.");
                    self.input.term_out.write_ln();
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
                        if (self.chars.xord[n as usize] as i32) < 48
                            || self.chars.xord[n as usize] as i32 > 57
                        {
                            self.input
                                .term_out
                                .write_text(
                                    b"! MF.POOL check sum doesn't have nine digits.",
                                );
                            self.input.term_out.write_ln();
                            let mut t7 = take(&mut self.strings.pool_file);
                            let r8 = a_close(&mut t7);
                            self.strings.pool_file = t7;
                            r8;
                            ret = false;
                            return ret;
                        }
                        a = 10 * a + self.chars.xord[n as usize] as i32 - 48;
                        if k == 9 {
                            break 'l30;
                        }
                        k += 1;
                        n = self.strings.pool_file.cur;
                        self.strings.pool_file.get();
                    };
                    if a != 461259239 {
                        self.input
                            .term_out
                            .write_text(b"! MF.POOL doesn't match; TANGLE me again.");
                        self.input.term_out.write_ln();
                        let mut t5 = take(&mut self.strings.pool_file);
                        let r6 = a_close(&mut t5);
                        self.strings.pool_file = t5;
                        r6;
                        ret = false;
                        return ret;
                    }
                    c = true;
                } else {
                    if (self.chars.xord[m as usize] as i32) < 48
                        || self.chars.xord[m as usize] as i32 > 57
                        || (self.chars.xord[n as usize] as i32) < 48
                        || self.chars.xord[n as usize] as i32 > 57
                    {
                        self.input
                            .term_out
                            .write_text(
                                b"! MF.POOL line doesn't begin with two digits.",
                            );
                        self.input.term_out.write_ln();
                        let mut t9 = take(&mut self.strings.pool_file);
                        let r10 = a_close(&mut t9);
                        self.strings.pool_file = t9;
                        r10;
                        ret = false;
                        return ret;
                    }
                    l = self.chars.xord[m as usize] as i32 * 10
                        + self.chars.xord[n as usize] as i32 - 528;
                    if self.strings.pool_ptr + l + STRING_VACANCIES > POOL_SIZE {
                        self.input
                            .term_out
                            .write_text(b"! You have to increase POOLSIZE.");
                        self.input.term_out.write_ln();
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
                            .chars
                            .xord[m as usize] as i32 as u8;
                        self.strings.pool_ptr += 1;
                    }
                    self.strings.pool_file.read_ln();
                    g = self.make_string();
                    self.strings.str_ref[g as usize] = MAX_STR_REF as u8;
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
            self.input.term_out.write_text(b"! I can't read MF.POOL.");
            self.input.term_out.write_ln();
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
