// Versioned Typst template for PsyApp immutable psychological reports.
// Inputs are bound strictly via structured JSON data (`data`), never interpolated.
#let report = json("data.json")

#set page(paper: "a4", margin: (x: 22mm, y: 20mm))
#set text(size: 11pt)

= #report.title

*Region profile:* #report.region_code \
*Client reference:* #report.client_ref \
*Issued (UTC epoch):* #report.issued_epoch \
*Minimum retention:* #report.min_retention_years years

#line(length: 100%)

#report.body
