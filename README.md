# document-extractor-rust

REST API that extracts structured data from receipts and invoices using LLMs.

Built with [actix-web](https://actix.rs). Files arrive over multipart upload,
the MIME type is sniffed with [`infer`](https://github.com/bojand/infer), and the
document is sent to Google's Gemini API (`gemini-2.5-flash`) with a
`responseSchema` derived from Rust structs via
[`schemars`](https://github.com/GREsau/schemars) — so the model returns
validated JSON matching a fixed invoice/receipt shape.

## Endpoint

```
POST /process-document/{document_type}
```

- `document_type` — `receipt`, `invoice`, or `other` (selects the extraction schema)
- Body — multipart form; files go in a field named `files` (one or more)

Response: `200 OK` with an array of `{ content, token_usage }`, one object per file.

## Run

```bash
cp .env.example .env   # set GEMINI_API_KEY
cargo run              # listens on 127.0.0.1:8080
```

## Layout

- `src/handler/` — HTTP layer: route + multipart parsing
- `src/service/` — Gemini `generateContent` call with inline base64 document
- `src/domain/` — `InvoiceStruct`, `ReceiptStruct`, shared `ItemStruct`/`PartyStruct`/`AddressStruct`
- `src/error/`, `src/utils/` — error types, MIME detection, JSON-schema helpers
