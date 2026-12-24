"""The sources of LaTeX, pinned, as one repository: @engine_latex_sources.

LaTeX is distributed as documented sources (`.dtx`) and scripts (`.ins`) that
unpack them. This is what //engine/latex unpacks and builds a format from: the
LaTeX of 1 November 2023, patch level 1, and the LaTeX3 kernel of 22 January
2024, which are the ones in the TeX Live that the tests compare with. Every
file is fetched by itself, from a commit, and has a checksum.
"""

_GITHUB = "https://raw.githubusercontent.com"

# The tags are release-2023-11-01-PL1, 2024-01-22 and v1.17.
_LATEX2E = _GITHUB + "/latex3/latex2e/7cac63f1fa933a4bc643d934feca3407133ab698"
_LATEX3 = _GITHUB + "/latex3/latex3/aef7d99ec16bf8bb8e38417b7b6a576ed13f468f"
_UNICODE = _GITHUB + "/latex3/unicode-data/aaf7b7ee84e76b6e94ab635bb3539c4a9963c4f9"
_TEXLIVE = _GITHUB + "/TeX-Live/texlive-source/37f4ceb41688570898f256c013a4657b19da9135"

# Directory here: (where its files are, {file: sha256}).
_SOURCES = {
    "base": (_LATEX2E + "/base", {
        "alltt.dtx": "de8b2f876c36df97b95f784512bd11db48e2ce66d061f3bf47f2bac8eed86eca",
        "alltt.ins": "6c5f9d57d9765ee4523f231b8ae845c9f03eb48c650242ea7bbb960ca15e5e70",
        "classes.dtx": "166265eee4de716575cdbfbac5b44b3049f9025e3a7bf3472ebe6642a73cb013",
        "classes.ins": "19e36680c9b8550369bf273106ebd1110240113f01f3ea3d6b8248ff33a92643",
        "cmfonts.fdd": "866247e6042684fa8444e6ae02262aa98b86ff47b9861bc29564e0d6a8dd6e75",
        "cmfonts.ins": "a228715aee8262652ca8e32c96368dbee952feabe69b08241e0df6ba81b7612a",
        "doc.dtx": "338972a95e0d37f6241407b5a580aa7cd5f9882f43beaeb3a053a6cec5cd6baa",
        "docstrip.dtx": "781ed040331187369d015a3eff365afc17023319460ff562ff8ee93947c6fb02",
        "docstrip.ins": "3757de1e8b8b7397e7a7342beab986a9847d998df8403746e5799a81ec4f2b5f",
        "ec.ins": "4762b894af21fb96792ec7ced1bfe08c7a663c3aee8b00ecd52f6e86aa459e85",
        "exscale.dtx": "360dfd31f522b95089749b112eed8d5c66c4328abc547804f7616353393967da",
        "exscale.ins": "17ed52e216c2ba90d4929f780999b5b7f1f14011805541c535f7ac6fcb6f5760",
        "fix-cm.dtx": "f4e797a05c17990b72038d9c3132d8c6bd797d4a11aecadac9a76cb035e8591c",
        "fix-cm.ins": "aae69dfa5a46774c882ca698b43b2aa757748129c3af1498ac133942000eb91a",
        "fontdef.dtx": "5b91c4f566ebc6f8913f4728a89439abc8c187dd2f2d25962ceacc868639fa25",
        "format.ins": "6874d6a89dd7c07e6d0f54aa2c1cba0754e8f1f1c9bdaa411d8eb46baccf6039",
        "graphpap.dtx": "f46667345dc3a926c6627d658d1a6147e18747e1f27245d09dccfc0fbc52766e",
        "graphpap.ins": "6406b50f7acb3b879dbc3ef8ec797054c9cc381a126aaf48f760c29543d8cb37",
        "ifthen.dtx": "955c547544e619a04bdef91cf84835eb2e04e5a492dad90026ea8ac4eeb30413",
        "ifthen.ins": "5920c090975bc2b8a05066242169cf9b3d3530a1241344aa7499b90521bce38d",
        "inputenc.dtx": "17b4cd596a2b533aed808ac8d794e2b7c26a5ba35c200a423621f6ef59e0a82e",
        "inputenc.ins": "e78a1e998727f101f70001216ab3f89a5d179bdb1050b225a445f0c4739e6d8f",
        "latex209.dtx": "15eb08604ae8c1033b4747e972d2e09dd450b538abf766fb36a40539241ad558",
        "latex209.ins": "4af3ee109769413f21b2025fe5ceb1e3b390cd9561c50f4f68b9a7743c40222c",
        "latexrelease.dtx": "1460556a002a83fd4f476f5a305b2031c035e4952a1ee6ddf43f20c64ba3a5c0",
        "latexrelease.ins": "fb97b27dd140898da3e399c288d3987ae700c880aa12db25bfac9bebbd9b744f",
        "latexsym.dtx": "55284c3712879d13b9ab13c03b6438ae3e15aa7e17513e7f3a3498717beccc85",
        "latexsym.ins": "829d1a1a3c012c53de6360a2bd028b7f34ea1cdf890a384a64cc8618d8894238",
        "letter.dtx": "61a803c0d8aa01f1bf78723856a61dd6d266d3142673c4800993501843947626",
        "letter.ins": "6c73eec51dba69a1756db8af2d65d56bbf67ecdbc426d4ccab314c942dd115c7",
        "ltalloc.dtx": "b9de974d451d268232a1de104be7d36e8228d1b9ceb27318b7a536acd564e67a",
        "ltbibl.dtx": "b89fb42f59f94079fce858f63c459e09a19628b8872cfceb3a85a2aa7bacf3e3",
        "ltboxes.dtx": "4cae6241fbf822bcf3a2c4b35b4e41d5e517cbf2705d13b30e67f6bcb723da23",
        "ltclass.dtx": "8d16f320dfb83562927d6b7ac681d3248684a0a71219e2a0db38e3ed30a26241",
        "ltcmd.dtx": "79034da4d8b9b652dbc2a235bea5b0d2303f7da1c54bb77f5328a67c2c1fff2e",
        "ltcmdhooks.dtx": "306ca9372c44935bde2f42e2d7687aeb2e7733b46e045d409c4eec2b45dfe73d",
        "ltcntrl.dtx": "f8343cf2e5f3fa547890d9cf1702f4ee96966832301049ff0a656e03df6b5ac2",
        "ltcounts.dtx": "d1abc3a88e7b29e8e5bf3b73d29705ecef817a67ef29b2b7533996bebff3281f",
        "ltdefns.dtx": "afd9e8488d466d5b0cf521d3535b640397f085a8037a7b713d34d0a654c4d193",
        "ltdirchk.dtx": "31af63652884c5c103f35a0f723585ed599dd9a276ab4d2949d416bec744f03c",
        "lterror.dtx": "9270700a187e88657b57dec50ede6be87173a6c2cb5a082d3edabe27699273ca",
        "ltexpl.dtx": "62fef2db8419d25ca9f2caadce36da80b7094fe923dabba9b9399bdb13e4dd1a",
        "ltfilehook.dtx": "55b7257b6fa9e27ae75c53d0d29cd393854c69e2252e3cd85e66dadd5dbb1398",
        "ltfiles.dtx": "3f22b223c9780e3e646a84722d180fdf3933a487f7e161e4fb1f2a93763a3435",
        "ltfinal.dtx": "f45e361a9f08011e510a1591f4d6028f0fee5b7556d83a8fb1ee1a1cfe2cb619",
        "ltfloat.dtx": "8516e4bcf360715233138af3364d848c7c50560a6b250f68d067620ee781e112",
        "ltfntcmd.dtx": "959073a3f131eadda8186f65c47431908930b3615320477f61a78d514f790798",
        "ltfssaxes.dtx": "466f7bd325131e567f683c87f6accaafbac4f3e9f5151583bd8f0bd3f503657e",
        "ltfssbas.dtx": "de28a8b24964d59173e6a6a17029a05c173696a91600b64def285f00fa39d312",
        "ltfsscmp.dtx": "7fa9782b0a657901be2f58096547f16fe9e50d7d866f7dc5c778aedbd10f1a0a",
        "ltfssdcl.dtx": "562667cceecb658bf2d0281357b9e565f2b9432df21a5429c70a54357968def6",
        "ltfssini.dtx": "a31a4714c1772b96655574dfd5c152921ee0ecf76bac49c6d10eb94b66d65b81",
        "ltfsstrc.dtx": "baf8834b433ab02a3b31f8a37b55f9e2d7e55428bdd2dbb9d656a8c2d78422f1",
        "lthooks.dtx": "2ebefcc044ea00021519a0a00c0c0584c703d7f3f942db5e5aa94d840783ba6e",
        "lthyphen.dtx": "62f2f7fb0e8fb15f3ee4c530e6d82e5330d46f746e7598df764f94d4033fe98a",
        "ltidxglo.dtx": "b50200f8fd2556948137534f441905f5a6fedbbfc051b28aeb166bbd5f316622",
        "ltkeys.dtx": "e186d631500acfa3c01a70f2ce5900e46be0f421e83abcdcb99a54755873b9e8",
        "ltlength.dtx": "d0f864f7d2461642671cf97a534b27e958dfc763c8a1ae40fba07cfdcbd0ff71",
        "ltlists.dtx": "054415e2244dd567e8802467c756cce49228ef0ed2bb7d6fb3a641241366e2c4",
        "ltlogos.dtx": "6814a821705c44893b0b3180da7a90f9e4f9ff5d15309e947d34abdc7ad3fab1",
        "ltluatex.dtx": "b7f46a83c643aa6721f7b3120adee2c69035293cc6ccb3940cd4fb04e881268e",
        "ltmarks.dtx": "aaacb832ada512d3144e3bffe7d669a5935abc8041786639d72a3567c3f99717",
        "ltmath.dtx": "3473171fa4a68a527937ca2e75738bc3440fc41519f0f9936a1a16c39dce6ffe",
        "ltmeta.dtx": "e2064dc8f7c364c37c8f8419c323197506bb644f45bc9803656e50b5fe40c490",
        "ltmiscen.dtx": "497c77dd8826a432103cfd1cf61ec2344843031f9ba86ced8f856a2d6cd6005a",
        "ltoutenc.dtx": "a6472da8ec07fd10de372d9a630a1ccfeca562dc12e228918bec97b066481702",
        "ltoutenc.ins": "1cdc6eeae0ba77da23b21b484315be8c96be1d590495a600eed3b458c431c499",
        "ltoutput.dtx": "15450bae5667746a92550e4f8d7bf85fe3f6c324600e02fcdbb89e380e848d75",
        "ltpage.dtx": "d3c70aac24d34ffb33398f1e83275a9f6d549312cd667c5b69dd9b66d2a1cf8a",
        "ltpageno.dtx": "e7ac7549af9d58ff1cb1b7238f740938999630a3185c659e6490dc238dca5dec",
        "ltpar.dtx": "6e61cafdc06b73b94a5b61bec155e8a9e090b0e760a4863b31d5b667df3c3d79",
        "ltpara.dtx": "3e657c071ff0b45716542ace77dee66c537429903d7df73ecd2b429f9c690278",
        "ltpictur.dtx": "601b91ceb49140f2cd642659bf9244d357e67bb0162a36a5d8dd5d2794b7c928",
        "ltplain.dtx": "cd426d3db793c8c1765bd8d37b15bcf62d5783a91a4961d64c83c5096bc1b041",
        "ltproperties.dtx": "45ab48ac074dd120c2e149d4feff5681e50a4c4d3a1755265a22cef01e2a4c7d",
        "ltsect.dtx": "5d760a1be7e78bd53bcb02eab96c3edbc36e6297a70c204a899481789fb280c3",
        "ltshipout.dtx": "7fc5a42bad21e5724cc37e66bb9bf3499c1486d47a7d4e182d37e6879ad23ba9",
        "ltsockets.dtx": "6f7e5b42c13e267d2c0fc0638f89c27f4af8cb520b90282d59e6c008d4b41a82",
        "ltspace.dtx": "76097d4f1cdc0ad1de561c1700551a0cb561afbeeeb246e67c29a9bb25ab5dd7",
        "lttab.dtx": "1eae0ce95a0659e49ab88abbd37847e6a987057a8b08acf8d422554705b763d7",
        "lttextcomp.dtx": "f99fa52bb770b9c61e410fffba706850a2d7fda653442ef181035cf02c6c3d3f",
        "ltthm.dtx": "d21cd986dc9c1a6955370727244bb641be3b3bf4451cdc51e40b57ad5fd815e9",
        "ltvers.dtx": "111d8550da82c0758e35c0022e10274e71572343fc29bff56bc690599cec9e02",
        "ltxdoc.dtx": "69b8de81c7ec56ab490d60a4fc0f4e0e173d1459525cac38facd6f7a5a24a2c7",
        "ltxref.dtx": "da6f880f7819398b5d445ca10f2ac4b09bab20aff35ecdd495e82bde28cb59f7",
        "makeindx.dtx": "56c86014dd049aa5289fdcbd9c4c8164bab88d1107258e8155b72a729909a800",
        "makeindx.ins": "2f48bdcf247452b1f5b61b506289ad1e2175048f0ca01425c047c5cd3360d278",
        "newlfont.dtx": "73b4b952617e69bc69400a0ae640c09ba3485d9b322f0db5c94cb00c29ea4ac6",
        "nfssfont.dtx": "63e34b284bb54af6bcdb35ed37f52f272f2a766b82ac7c717eaa7d0ee57ea22b",
        "nfssfont.ins": "688f12c7b25707cfd0a2db01000c9f8613a2969b858b59f04ebba55a2c0b7923",
        "oldlfont.dtx": "57cb7f024e07bb4e5f74848166cfd174d825976029b4144c82793c06472cc264",
        "preload.dtx": "c82da01b439106966a62199452156cf25b1458c028b83631a18f1fddcac51624",
        "proc.dtx": "5ac6413b7ae8049f761581ac1f75f588583d17223f1fbdec8f1f46dd50d224bc",
        "proc.ins": "ba249e91b630c1a9ae80e279d27258a63c9c337c86e621d9e950d609bd84c630",
        "sample2e.tex": "f135855f870c31f1101001bdb75b11e94a23c2605f7ab5dffa1299d53b1977cc",
        "slides.dtx": "d11221034a9d2eaf94cc19bf3c983faa6f3fc4f096790fbcf8575c5d452d0a21",
        "slides.ins": "b0fb9ef916aceeb3167853402707171506dd847e1a6e58c5168df0b84d39d3be",
        "slifonts.fdd": "4909fca3a264ea66404a6ef71b70d7e2323a7f8cc97c795311081122b914b308",
        "small2e.tex": "6995024e85f537d32eef704a81d7f53b84aa06cb23361559d3fea3b6c5653627",
        "syntonly.dtx": "cab1b886feceffd13717bd94147cc673d1e717ec2a4676f7bb8e8cb6875b0449",
        "syntonly.ins": "c78f523ceb118b082c0d27d665e244a22aea2633aefdbef1bead118ccd15277d",
        "tulm.fdd": "198d7ceef80f6450da7ee88d4dc9ac8c9fce5c8fea8c4a216953e5b0f9908161",
        "tulm.ins": "62bc2d76e0bf4b1830d61e04e0e0f3b16e4b74452957a6687d471b44feae866b",
        "unpack.ins": "bdff939f5153cdc41a9ea6ba38ab9cf09632bb1e49ac72119236653abda887e0",
        "utf8ienc.dtx": "fe3316a6b05f360b7260fb65e9e3fb153fe48d67753c5ef31170d4f17cf8390f",
    }),
    "firstaid": (_LATEX2E + "/required/firstaid", {
        "firstaid.ins": "7cd43d8190ec1f2e5e6d0773c8b19958eb88c95a121910b68fc2727e2d74e9b2",
        "latex2e-first-aid-for-external-files.dtx": "1f2323dcd397346acb1e28e8a848e0457e8f7bdd77a9e74d3157c0bf540137a9",
    }),
    "tools": (_LATEX2E + "/required/tools", {
        "multicol.dtx": "4d5c3a1c2f5ae31c06ebf87524f789064d7e7c83b44138809bf64813851ec131",
        "multicol.ins": "b9f06af9041ea816dc00252c6e93fca7583f0523705dc53562077590fd00ced3",
    }),
    "l3kernel": (_LATEX3 + "/l3kernel", {
        "expl3.dtx": "6c507bb860f9f7230cc4ce137bfc03d4ce58893774e261ffc2469cbbb4233a08",
        "l3.ins": "57a41bdb61a49611d6f81d35a5196fc4d4ea942ca66240796ccb92ea6a72d01a",
        "l3basics.dtx": "61f263ac1ececc6217f3e608f2deb16d339356fc0ee5102be6d76fc720e98ff1",
        "l3bitset.dtx": "10d717253769048ba6a9dca32c971039fd3e3e270fafc9020fbc1ccf426a968a",
        "l3bootstrap.dtx": "3a92d7c413d2add90e19dfdddad09d9cf7e643efb282bc3e91da80ad95052dc4",
        "l3box.dtx": "dd28f93a59cd58b919a2ed092e509b7159e74b78b6f08e7f09c1b35a9f021077",
        "l3cctab.dtx": "c84147c496dd8590f6603b5521119facf00057d3e5d81bddc09a6254810f5f87",
        "l3clist.dtx": "a802882962bf0bfb1973203dc636085116521832d11b1f0e2d6cb93fa0a180b7",
        "l3coffins.dtx": "b36f301a3da311b2c4c552cf7a3ba4569290ea4f181165e5ce10daad0c5ea771",
        "l3color.dtx": "8cd032a82790f31661fac22eb0a35e5a182a2ed99f5557109d87a408a6fd1389",
        "l3debug.dtx": "2333859ab9970d1dfef43d1459bdef43bdae4a5272fec08cc3db6d0a900c5da0",
        "l3deprecation.dtx": "652e45e69fed85259db2f0ab1c600ee65225ca47bb12eb493b6b8ae1cb361f55",
        "l3doc.dtx": "55866f9b155be974246c5695ec1f9fa87d976f4572b49f9f800c033f8aebabee",
        "l3docstrip.dtx": "0820bfd3b1e797657020d3f6b44f3d6b75a9c73378d5c7f3fff9966a6b5344b3",
        "l3expan.dtx": "62b47f15984782965e9b2093046d238e7a2dc1500fe1a7608ab5b57243fda01f",
        "l3file.dtx": "86b4fd9f099a05420007ba5594a8768e193da08336fb6d3f1438b6f3fac22d21",
        "l3flag.dtx": "40f5332cf02c3cf074fdbad2f36ce57e7148a2f59a52284d17f62fbe0405286c",
        "l3fp-assign.dtx": "76103c4c9023fcee245e78f1778e70e43dbf5651ac0916f55ef5898015a079cb",
        "l3fp-aux.dtx": "6d1654225e16f134687df0c562e5ac5ad825c07576edaacffce710111a0b42db",
        "l3fp-basics.dtx": "e1543939ac899a2633e76b6ce7a4bec41aa28e41b32e08b3a71cedc3be1f3d47",
        "l3fp-convert.dtx": "20d7483d222ff40561514bfea37e0c4829ffb5442b2a0a20d1b340a328ec2102",
        "l3fp-expo.dtx": "859a1305af7e1daba5dfc4ad26336d790b9a452d0633195afb904737acdba2eb",
        "l3fp-extended.dtx": "dc57de454bf73cdd47636f25a416147c0e25ea842167922c3048863470d7ef2c",
        "l3fp-functions.dtx": "c93a390e0f6ca567fb4f24d6b60cfdf371ff3d6040ce167ef6f74807d9195375",
        "l3fp-logic.dtx": "7f9689cb4a7a03accd75dcafffe5c0b04131e1a919ed3d7e76995d64f9caacbf",
        "l3fp-parse.dtx": "a0322339063e3ca108d204adecc66761098d523f6e0d5411b2d57448da52b406",
        "l3fp-random.dtx": "175bff88201be491308e3fb2a3453aa71558b3a1fc3be485da17fc42a9091b0f",
        "l3fp-round.dtx": "fed8314a43a767d380bb7788448d349436e916889333adbe8026e526196b813a",
        "l3fp-symbolic.dtx": "de16283ebc554c1d89eb8c6fa8290174e5c7e420409f60a72e4556fd8ddb3f3c",
        "l3fp-traps.dtx": "9fffc3ae88f537e73e566d8f8a984c93f2fce44237f87038ea18583233dd17ac",
        "l3fp-trig.dtx": "9f0a3b959091ff3579e20d3b58f504c7ea890a6e7fe2631d72f4318314b10141",
        "l3fp-types.dtx": "477a085341fc377740c6d27061aa57d8ee8367d43340ded3020fff65470e0498",
        "l3fp.dtx": "cecf2a1d40cfcde5d7829d043ee6b6fd37ecb21c2dc64b2bbae0f5aaaf370fb0",
        "l3fparray.dtx": "949f4a7f042ffa259a30f9fe96550a60f17ea02cd1d3e0d303675d0896c49865",
        "l3int.dtx": "4bd906723c53db0b667a2dbdb151a3516c1b5d14a2ea6094b45e8110e4ae841f",
        "l3intarray.dtx": "1130f481d05b624440dda21d5a7760b6394d2deb48c7fb27d84d75d682fc4704",
        "l3keys.dtx": "ff6643dbcbc0bb357a15932d029bf47f230351309b9497122cf25e9d85ed2cb3",
        "l3legacy.dtx": "293e32e32b73e2a5cf1a391771ea5366a9418b6ca973db0958567e363ea9ca00",
        "l3luatex.dtx": "9f501f495445ce04bd940e8ea0e21061615fdb4a8f4c5cc481fc5999414bd350",
        "l3msg.dtx": "c3d6daa20256db9534cbdf0456a9616e1829457a2f5a9600449932ee2969332e",
        "l3names.dtx": "d7f739f8168281b1218def42cc87aabfde3fee1ca1c13383a9017d92783f8715",
        "l3pdf.dtx": "a00745ff790a7bec57593a06fadc5435ecc8909fbce7d1b32d462039db1c28d3",
        "l3prg.dtx": "536dbb019f36a859f8029c7ada9c23dd8ce8577fc29f125cbff1a3fc076da869",
        "l3prop.dtx": "37f3f8aadf92c4b0f10207cd0efd99968e844eea1647fbdd13486e480bb29035",
        "l3quark.dtx": "849680d381978ae13c9331a160190ff7e4595e04c3ce9d8e87d10f4962872b0c",
        "l3regex.dtx": "784248161137110efdcd94ea7453d09ed85634d3d26e9241318b6c106b4067ff",
        "l3seq.dtx": "245b870ac104505fe1dc3874f5982b1572d875b5baac1a6ef0f0a358e79b27b4",
        "l3skip.dtx": "61f7ea8fc8c2216773623a052e2bbd00671b90cc7168f483c3d470146d816366",
        "l3sort.dtx": "32692bc027835b653841cff7a9bde69446e06d4a1877830ec7175ed033a5d800",
        "l3str-convert.dtx": "2532676ba4e628c14ad97832a592d3ba180b2e61dd5a122647254b62b364e913",
        "l3str.dtx": "6e36a434c93a733bb139f0f91594e1cf8f35794ae3f7c8e52498061cb51c92b9",
        "l3sys.dtx": "89b3620696c9bce2aad1047492cceb16f01f69f12e8eb15b8edf508d37e08da9",
        "l3text-case.dtx": "c0ab172b1c72bc2f9fafeb57b361539e71ad99d69c8cb51cc613e6c8efdaa919",
        "l3text-map.dtx": "af98e068e719be9a0959f296e6022616bab1f8cb4b095b25cf613f20e95fdc34",
        "l3text-purify.dtx": "7a61203943c7af0b7608d49ee186e56c9dafe04bd712f170b80dcfe57f402904",
        "l3text.dtx": "5249bbc67a8c118daed0ff24fd357e69b182af5ee833528255640cd1a972c7eb",
        "l3tl-analysis.dtx": "23c66a66879ff4f4ec411261bd5228a9f4ad9353ea1e07ac1de2be83ee893a12",
        "l3tl-build.dtx": "332c38f18c62b63feb3c567e1be55267b300b3fbdc2f627dd9c97fd6ea52e766",
        "l3tl.dtx": "fa5037de872fb6a25528eeabc439bdce40bb296d4f7fef7d77cf9ce3d49ae859",
        "l3token.dtx": "bdc62757234a80e34fd6c470123a98605984368cd9831356ff9a7e22a16244a3",
        "l3unicode.dtx": "10754e22aa18a2faa477dfc3acbb87c8974bc84f872808c26c0c1968c04023ad",
    }),
    "l3backend": (_LATEX3 + "/l3backend", {
        "l3backend-basics.dtx": "45296ca0743176153b24f7d2d2fe7e2fce3b25963da42d105caaf28a8f24f205",
        "l3backend-box.dtx": "83f994b9915ea48812e3203271416831eb4bcfa309bf80dec341a5d4ca4af3c5",
        "l3backend-color.dtx": "a893278ad61d0c265e16ead1cc19a7412de221b23320b305307a4346e4ca73f4",
        "l3backend-draw.dtx": "fb9f197cedeb8bc1d64ff057216bde66a9f449cc31890fa9fe22dd3feb6f8aa8",
        "l3backend-graphics.dtx": "97a65a764d2c191145324230b347d85da28dd7baa0f8eac7a28e6e5c2a95d063",
        "l3backend-header.dtx": "a715991eeea28766553146c689cd81c5ea9fdca4d51af05a1216166022be2975",
        "l3backend-opacity.dtx": "bc73f1e20ec1fa2921bb0b9bd02dc1baac6e2dced21fd12bb9ede7bd633779de",
        "l3backend-pdf.dtx": "f11baf05157016a9de809abe6972fbe7cf126502bc728a79a6fc9c6e9bffb4d3",
        "l3backend.ins": "01b2ae24fc989ac47d87d0a683b1538c5dc70110df27ec7f2b7e59cd511ab8fe",
    }),
    "unicode": (_UNICODE, {
        "CaseFolding.txt": "4e55acfdc32825a22e87670e9056a3bf94ad7c5400065778e9e10f8314372bcf",
        "GraphemeBreakProperty.txt": "a7e52eee647e52dc210b8719b4d7037276f4b353810293d69377fc46374cec3f",
        "SpecialCasing.txt": "55a477efd933a52cd27e6a9bf70265bb2d8814af31aab07767abc8eb421f27ef",
        "UnicodeData.txt": "2fc713e6a31a87c4850a37fe2caffa4218180fadb5de86b43a143ddb4581fb86",
    }),
    "pdftex": (_TEXLIVE + "/texk/lcdf-typetools/lcdf-typetools-src", {
        "glyphtounicode.tex": "395e568c1f4db5e89013e6aa4aac22a668b543256a20b4349436070356870851",
    }),
}

_BUILD = """\
package(default_visibility = ["//visibility:public"])

# Where the tree starts, for rules that need its directory.
exports_files(["base/unpack.ins"])

filegroup(
    name = "sources",
    srcs = glob(["*/*"]),
)
"""

def _latex_sources_impl(ctx):
    pending = [
        ctx.download(
            url = "{}/{}".format(base, name),
            output = "{}/{}".format(directory, name),
            sha256 = sha256,
            block = False,
        )
        for directory, (base, files) in _SOURCES.items()
        for name, sha256 in files.items()
    ]
    for download in pending:
        download.wait()
    ctx.file("BUILD.bazel", _BUILD)

latex_sources = repository_rule(
    implementation = _latex_sources_impl,
    doc = "The documented sources of LaTeX and LaTeX3, and the Unicode data they read.",
)
