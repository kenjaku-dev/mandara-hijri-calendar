# Third-party notices

## Umm al-Qura month-length data (`src/calendar.rs`, `UMMALQURA_MONTH_MASKS`)

The 145 month-length bitmasks for 1356–1500 AH are derived from the
`UMALQURA_MONTHLENGTH` table in ICU4C
(`icu4c/source/i18n/islamcal.cpp`), re-packed so that bit `month - 1` is set
when the month has 30 days. Source: <https://github.com/unicode-org/icu>.

> © 2016 and later: Unicode, Inc. and others.
> License & terms of use: <http://www.unicode.org/copyright.html>

Distributed under the **Unicode License v3**:

> Permission is hereby granted, free of charge, to any person obtaining a copy
> of data files and any associated documentation (the "Data Files") or software
> and any associated documentation (the "Software") to deal in the Data Files
> or Software without restriction, including without limitation the rights to
> use, copy, modify, merge, publish, distribute, and/or sell copies of the Data
> Files or Software, and to permit persons to whom the Data Files or Software
> are furnished to do so, provided that either (a) this copyright and
> permission notice appear with all copies of the Data Files or Software, or
> (b) this copyright and permission notice appear in associated Documentation.
>
> THE DATA FILES AND SOFTWARE ARE PROVIDED "AS IS", WITHOUT WARRANTY OF ANY
> KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
> MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT OF
> THIRD PARTY RIGHTS. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR HOLDERS
> INCLUDED IN THIS NOTICE BE LIABLE FOR ANY CLAIM, OR ANY SPECIAL INDIRECT OR
> CONSEQUENTIAL DAMAGES, OR ANY DAMAGES WHATSOEVER RESULTING FROM LOSS OF USE,
> DATA OR PROFITS, WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER
> TORTIOUS ACTION, ARISING OUT OF OR IN CONNECTION WITH THE USE OR PERFORMANCE
> OF THE DATA FILES OR SOFTWARE.
>
> Except as contained in this notice, the name of a copyright holder shall not
> be used in advertising or otherwise to promote the sale, use or other
> dealings in these Data Files or Software without prior written authorization
> of the copyright holder.

## Mandara plugin interface (`wit/plugin.wit`)

`wit/plugin.wit` is an unmodified copy of
[`crates/mandara-plugins/wit/plugin.wit`](https://github.com/theHamdiz/mandara/blob/main/crates/mandara-plugins/wit/plugin.wit)
from [Mandara Shell](https://github.com/theHamdiz/mandara), which the Mandara
plugin guide instructs authors to copy next to their crate. Mandara is licensed
under **GPL-3.0**; this project is therefore released under
**GPL-3.0-or-later**, the same license as Mandara's own `moon-phase` example.

## Artwork style

`icon.svg`, `icon.png` and `cover.png` follow the public Mandara plugin artwork
guidelines (`assets/README.md`). `cover.png` is composited over Mandara's
`assets/artwork/twilight.png` backdrop (GPL-3.0, Mandara Shell).
