What TeX Live 2023 (its pdfTeX 1.40.25, as Debian and Ubuntu package it) wrote
for the documents of `//engine/latex:documents_test` and
`//engine/latex:pdf_test`.

`unpacked.sha256` has the checksums of its own files, wherever it has a file
with the name of one that `//engine/latex` unpacks or reads.

The rest was made in a copy of the directory that `//engine/latex` builds, with
`small2e.tex`, `sample2e.tex`, `classes.dtx`, `ltfssbas.dtx` and `ltoutenc.dtx`
beside its files, and TeX Live's search paths turned off:

```sh
export SOURCE_DATE_EPOCH=1000000000 FORCE_SOURCE_DATE=1
export TEXINPUTS=. TEXFORMATS=. TEXFONTS=…/engine/fonts
pdftex -ini -etex -translate-file=cp227.tcx '\batchmode\input latex.ltx'
for run in 1 2; do
    for document in small2e.tex sample2e.tex classes.dtx ltfssbas.dtx ltoutenc.dtx; do
        pdftex -fmt=./latex "\batchmode\input $document"
    done
done
```

`documents.sha256` has the checksums of the DVI files of the three `.dtx`
documents, which have 59, 28 and 50 pages.

`pdf.sha256` has the checksums of the PDF files of the first two documents. They
are from the same format, in the same way but for

```sh
fonts=…/engine/fonts/type1
export T1FONTS=$fonts ENCFONTS=$fonts TEXFONTMAPS=$fonts
pdftex -fmt=./latex "\batchmode\pdfoutput=1 \pdfsuppressptexinfo=1 \input small2e"
```

`\pdfsuppressptexinfo=1` leaves out the line that says who built pdfTeX.
