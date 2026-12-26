// Versioned Typst template for PsyApp payment receipts.
// Inputs are bound strictly via structured JSON data (`data`), never interpolated.
#let receipt = json("data.json")

#set page(paper: "a4", margin: (x: 22mm, y: 20mm))
#set text(size: 11pt)

= Payment Receipt #receipt.receipt_id

*Region profile:* #receipt.region_code \
*Client reference:* #receipt.client_ref \
*Amount paid:* #receipt.currency_symbol #receipt.amount_formatted \
*Issued (UTC epoch):* #receipt.issued_epoch
