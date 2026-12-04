<!-- Copyright (c) 2026 srt8hellcat2-ui. SPDX-License-Identifier: MIT OR Apache-2.0 -->
# NiftyDesign unsigned alpha: release notes

NiftyDesign is an unofficial alpha that opens Microsoft Publisher (.pub) files from Publisher 2002 and newer (and, experimentally and only in part, 97, 98 and 2000), lets you edit their content, and exports PDF. It is the full DesignCraft desktop app, built from DesignCraft 0.21.1 by the ArtCraft team, with a Publisher importer added. Publisher 97, 98 and 2000 files open through an experimental, partial recovery. It is not affiliated with or supported by ArtCraft or Microsoft. This download is for Windows x64.

## What changed in alpha.11 (since 0.21.1-nifty-alpha.10)

- Built on DesignCraft 0.22.0 (was 0.21.1). The upstream changes come with it; NiftyDesign's name, icon, About box and Publisher reading are unchanged. Every Publisher 97, 98 and 2000 file we compared looks exactly as it did in alpha.10.
- Publisher 2002 and newer: a line break the author made with Shift+Enter (stored as a line feed inside the paragraph) was dropped, so the lines ran together ("Human ResourcesDepartment"); it is now a line break. The warning that called it a page number or date is gone for these files.
- Publisher 2002 and newer: page numbers stored as "Page #" or as a footer holding only "#" become a live page number. A "#" anywhere else ("Order #:") stays text.
- Checked on this build: formatting, lint, the asset and layering checks, the web build and the full test suite pass; the donated files open as before (51 of 52 older files, all newer and Publisher 98 files).
- Not done: everything listed as Partly or Not yet in the README, including date fields, the rest of the shape types, tables in old files and the colour items, each with the files we would need.

## What changed in alpha.10 (since 0.21.1-nifty-alpha.9)

- Publisher 97, 98 and 2000 files, Publisher 98 layout: fills and borders were read from the wrong place in real Publisher 98 files (the fields sit two bytes earlier than in the files checked so far), so none was applied. The reader now spots that layout and reads the right bytes. Panels, bands and outline boxes in 98 files now draw where they have a colour we can read.
- Clip art: the reader only recovered bitmaps, so vector clip art stored directly in a picture record (the snowman, tree icons and headline art of a 98 newsletter, the cartoon figures of a sales flyer) was missing. It is now placed at its frame. Publisher recolours clip art to the colour scheme, so the colours can differ from Publisher's.
- Outline boxes (the box around a picture or text frame, the outer rectangle of a sign) are drawn with their stored line weight.
- Gradient panels are drawn in their first colour (the end colour and direction are not read). Text coloured by one of the first five colour-scheme entries takes that entry's colour.
- Page numbers written as "Page #" become a live page-number field. A "#" anywhere else stays literal.
- Characters of the Symbol font (bullets, Greek letters, arrows, maths signs), stored as private-use characters, show as the real characters instead of boxes.
- Publisher 2002 and newer: a file with one damaged table no longer fails to open (the table is imported as plain text with a warning), and the trapezoid, plus sign, pentagon arrow, donut and straight connector shapes are drawn instead of becoming rectangles.
- Checked on this build: the 52 older donated files and 28 further donated files re-run (the same one file that is not a Publisher file is the only one that does not open), formatting, lint, the asset and layering checks, the web build and the test suite pass.
- Not done, and the README now says exactly which files would settle each item: colours the scheme lists by number and shaded fills, shapes, lines and arrows with their colours, tables (the cell grid of the old files was not found), Wingdings and other symbol fonts, date fields, cropped pictures, and the eight earliest files (a different, older layout format) still open as text only on one A4 page.

## What changed in alpha.9 (since 0.21.1-nifty-alpha.8)

- Publisher 97, 98 and 2000 files: empty panels, bands and backgrounds are now recovered. Many frames carry no text and exist only as a fill; they were thrown away and are now drawn behind the pictures and the text (for example the purple page background and the lavender text panel of one flyer).
- Colours: the document's colour scheme (its name and palette) is now read, and frame fills that point at scheme colours 1 to 5 use the scheme's own colours where the swatch is known. Fill numbers from 1 to 39 are read as positions in the Office standard 40-colour grid (the yellow headline strips of one postcard, the green and navy direction cards of another). Text whose colour is not decoded becomes light on a dark fill, so it stays readable.
- The page size of these files is no longer called an estimate: in all 28 sample files that store one it is an exact standard paper size (a note says it was not compared with Publisher's own page setup).
- Text that takes its size from a style now also shrinks when its frame cannot grow, which clears some overset errors.
- Checked on this build: all 52 donated files re-run in the desktop app (51 open; the 52nd is not a Publisher file), and the same files that were saved, edited and reopened in alpha.8 behave the same. Formatting, lint, the asset and layering checks, the web build and the test suite pass.
- Not done, and shown as such in the README: shapes and lines are not recovered; colours that come from colour schemes on text, scheme entries 0, 6 and 7, the 17 greys and the numbers of tinted fills are not decoded; a table stored in a frame (two of the 52 files) is still shown as one overset text frame; the eight earliest files (a different, older layout format) still open as text only on one A4 page.

## What changed in alpha.8 (since 0.21.1-nifty-alpha.7)

- Fixed, Publisher 97, 98 and 2000 files: a text frame that had to grow could grow over a picture or WordArt that only partly overlapped it (seen in Advertisement - Hotels.pub, where the headline text ran into the "Give Your Business Travelers" WordArt). A frame now stops at any neighbour above or below it, whether or not it overlaps the frame a little.
- Fixed, PDF export: the stored drawings of WordArt and clip art from these files were left out of the PDF with the warning "SVG drawing exceeds the PDF area or filter budget". They are now in the PDF.
- Checked by hand on a build of this code: all 52 donated files re-opened (51 open; the 52nd is not a Publisher file), ten of them were saved as .designcraft, edited, closed and reopened with their pages, objects, pictures and edits intact, and the Hotels PDF now shows the WordArt.
- Not changed: shape fills and line colours, lines, tables, cropped pictures, page numbers and dates, and saving back to .pub. A very long story in one frame can still show as overset, and some text can still run a little past its frame because the replacement fonts are wider.

## What changed in alpha.7 (since 0.20.1-nifty-alpha.6)

- Rebased on DesignCraft 0.21.1. Publisher files open through DesignCraft's new background-open path.
- Publisher 97, 98 and 2000 recovery: a frame that has to grow to hold its text now stops at the next object below it and at the bottom of the page, and grows upward into free space when it cannot grow down, so recovered text no longer runs into neighbouring objects or off the page.
- When a frame still cannot hold its text, the type is made slightly smaller (up to five steps of 6 %), and empty paragraphs at the very end of a story are dropped, instead of reporting an overset error for text that is visible.
- A story that is still too long for its frame after that (for example the long price table in Bonus Bonaza.pub) still shows as overset. That is deliberate: we do not shrink it to an unreadable size.
- All 52 donated test files were re-run in the desktop app on this build: 51 open (32 through the 97/98/2000 reader, 19 through the Publisher 2002+ importer); the one that does not open is not a Publisher file.
- Not changed: shape fills and line colours, lines, tables, cropped pictures, page numbers and dates, and saving back to .pub in Publisher 97, 98 and 2000 files, and table fills, borders and padding, numbered lists and tab stops, and other WordArt shapes in newer files.
- Checked on this code: formatting, lint, the asset and layering checks, the web build and the test suite pass, except two of DesignCraft's linked-file tests that compare Windows paths written with different separators; they fail on Windows because of how the tests are written, not because of Publisher code, and were skipped.

## What changed in alpha.6 (since 0.18.0-nifty-alpha.5)

- Rebased on DesignCraft 0.20.1.
- NEW, experimental: Publisher 97, 98 and 2000 files now open instead of being refused. They open as a new document with the text where it was stored (where that can be read), with fonts and sizes, bitmap pictures, the stored drawings of WordArt and clip art, and some frame fills. Some older files open as text only on one A4 page, with their page size read from the file when it is there. Shapes, lines, tables, most colours and the exact page order are not recovered, symbol-font characters can show as boxes, and the result can look quite different from the original. A notice on every such file says so.
- Single-byte text in those older files is read as Windows-1252. That is inferred from where quotes and apostrophes fall in thirteen files, not confirmed, and every report says so.
- One early flat Publisher file format is still refused, now with an accurate message instead of "not a Publisher file".
- A failed open's error no longer stays in the status bar after later files open.
- Checked on the alpha.6 code: the full repository CI gate passed (formatting, lint, tests, assets, layering and the web build). All 142 controlled files import. 21 of 24 real Apache files open (the other 3 are deliberately damaged), and 51 of 52 donated real files open, including in a developer build of the desktop app on one Windows 11 PC.
- Not changed: table fills, borders and padding; numbered lists and tab stops; other WordArt shapes; page numbers and dates; saving back to .pub.

## What changed in alpha.5 (since 0.12.0-nifty-alpha.4)

- Rebased on DesignCraft 0.18.0.
- A table with inconsistent stored dimensions no longer fails the whole file (issue 44, a calendar with one table per month). The table is drawn from its stored sizes and a warning names what was approximated.
- Files with several tables get each table's text in its cells. When a check fails, the old behaviour is kept (the text stays after the table) and a warning names the reason.
- A table frame shorter than its stored rows is made taller, so the last rows are not cut off.
- NEW: Table > Calendar > Set Year retypes month headings, day numbers and week rows for a year from 1900 to 2200, in one undo step. It keeps typed notes. It understands English full month headings and a Sun-Sat or Mon-Sun weekday row only. A calendar edited here saves as `.designcraft`, not `.pub`.
- Checks on the issue 44 calendar: all four pages are complete; Set Year was right for every year 2027 to 2040, for jumps such as 2026 to 2031, and for 1900 and 2200, compared with an independent calendar; the menu, dialog, undo and redo were tried by hand in the app.
- The controlled-sample and real-batch numbers were unchanged when the cell-text change was checked (142 of 142 files import, 152 of 152 objects, 111 of 111 scored objects within 1 point, 52 of 52 texts, 111 of 111 styles; real batch 9 / 10 / 2 / 3). They were NOT re-run for the later table-height change or for Set Year.
- Not changed: table fills, borders and padding; numbered lists and tab stops; other WordArt shapes; page numbers and dates; Publisher 97, 98 and 2000 files.

## This is a test build, and we need your help

The maintainer has run an earlier alpha on one Windows 11 PC with one inkjet printer. There it launched, opened Apache's public Sample2.pub test file, a flyer and a business card were built in it, saved, reopened after a restart, exported to PDF and printed. That is the only Windows PC tried by the maintainer so far, so you may find problems we have not. We also have no collection of real people's Publisher files: so far we tested with public Apache POI sample files and with files we generated. That is why we are asking you to try your own files and tell us what happens. Whatever you find, good or bad, is useful.

## What opening a file does

Opening a .pub never modifies your original file on disk. NiftyDesign opens a converted copy as a new, unsaved document. That copy can look different from what Publisher shows. Some features are lost or simplified (table fills, borders and padding, WordArt letter shapes and spacing, numbered lists and tab stops, page numbers and dates, for example), and not every loss gives a warning. Always compare it with your original. Publisher 97, 98 and 2000 files open only through an experimental, partial recovery, and the result can look quite different from the original.

## Unsigned download, SmartScreen and Smart App Control

The app is not signed. Windows SmartScreen will warn. After verifying the checksum, if you choose to run it, select **More info**, then **Run anyway**. Extract the entire zip before starting `designcraft.exe`.

On Windows 11 PCs where Smart App Control is turned On, Windows can block an unsigned app completely, with the message "An Application Control policy has blocked this file" and no Run anyway option. This happened on the maintainer's own PC to a rebuilt copy of this app, which was blocked the first time and ran normally a few hours later with no change on our side. If you see it, read the Smart App Control section of Known limitations for your options. We plan to apply for free open-source code signing.

## Check your download

Download the zip and its separate `.zip.sha256` file into the same folder. In PowerShell, change the version below to the version you downloaded:

```powershell
$zip = 'NiftyDesign-0.22.0-nifty-alpha.11-windows-x64.zip'
$line = (Get-Content -LiteralPath "$zip.sha256").Trim()
$hash, $filename = $line -split '  ', 2
if ($filename -ne $zip -or $hash -notmatch '^[0-9a-fA-F]{64}$' -or
    (Get-FileHash -Algorithm SHA256 -LiteralPath $zip).Hash -ne $hash) {
    throw 'Checksum mismatch; do not run or extract this download'
}
'Checksum matches'
```

The sidecar verifies the finished zip before extraction. `SHA256SUMS` inside the zip lists the hashes of its other files; it cannot hash itself. A checksum checks integrity, not the identity of the sender; it is not a signature.

## Verified and unverified

This version (alpha.11): built and smoke-tested automatically on Windows by the release workflow. Its code was also run by hand on one Windows 11 PC in a developer build, where it opened 51 of the 52 donated files in the desktop window (the 52nd is not a Publisher file). The downloadable zip itself has not been run by hand yet, and typing into table cells and printing were not tried with it. Alpha.5 was opened by hand on that PC with the issue 44 calendar (Set Year, undo, picture moving).

An earlier alpha worked on the maintainer's one Windows 11 PC: launching, opening a .pub, editing, saving and reopening, PDF export, printing on one inkjet printer, and Arial and Times New Roman found as installed fonts.

Not verified: other PCs and other printers, the native print dialog and file dialogs, and mouse-driven editing in a full session. Real files often open with warnings and can differ from the original layout. Keep your original files and check the exported PDF. See [Known limitations](https://github.com/srt8hellcat2-ui/niftydesign/blob/main/docs/KNOWN-LIMITATIONS.md).

## Reporting problems

Report issues at https://github.com/srt8hellcat2-ui/niftydesign/issues. Issues are public: attach a file only if everyone may see it, and do not attach personal information. Follow the [sample request guidance](https://github.com/srt8hellcat2-ui/niftydesign/blob/main/docs/SAMPLE-REQUEST.md).
