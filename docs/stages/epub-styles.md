# EPUB text styles

Reflowable EPUBs use book formatting by default. In Reading settings → Layout, choose the current book and enable **Ignore book CSS** to use the reader profile. The same preference can be set for EPUBs or all formats. It only affects EPUBs. Semantic emphasis such as strong and italic text survives the switch.

The reader extracts a subset of text formatting from local linked stylesheets, local imports, style elements and inline declarations. It handles simple type, class and ID selectors, groups, child and descendant relationships, specificity and important declarations. It supports text alignment, indentation, margins, padding, font size and weight, line and letter spacing, small caps, text transforms, emphasis, decoration and superscripts or subscripts.

## Limits

The worker returns typed style properties and text offsets. Book HTML and stylesheets are never installed in the application document. External resources, font faces, colors, generated content, complex selectors and fixed positioning are excluded. Image sizing accepts only [bounded percentage widths for heading ornaments](reader-images.md#epub-image-sizing). The reader retains control of themes, fonts and illustration sizes. Units and inheritance are approximate. Spacing and sizes are bounded. Page breaks may change.

The archive reader accepts up to 64 declared UTF-8 stylesheets of at most 512 KiB each and 1 MiB in total. The worker limits import depth, rule count and matching cost. Missing or unsupported styles fall back to the reader defaults.

## Checks

Native tests cover archive resolution. Unit tests cover local imports, cascade, inert values and profile persistence. Browser tests exercise the opt-out on desktop and phone layouts. Four private EPUBs were compared locally with and without formatting. All 187 documents retained the same logical text, image references and ordering. The test books are excluded from Git and release packages.
