# Wasm reader

The model, reducers and view of the Search and Jobs prototype. It holds no capability.
[web/reader-wasm](../reader-wasm/entry.blood) exports it, [web/shell](../shell/reader_view.blood)
writes its document and [app/server](../../app/server/reader.blood) serves it. How to try it and what
it does: [docs/blood-wasm-ui.md](../../../docs/blood-wasm-ui.md).

[build_id.blood](build_id.blood) names the build of these sources. After changing them, or
`package.lock`, run from `blood/` and commit the result:

```sh
blood run inkpipe.embed.main
```

```sh
blood --frozen test inkpipe.web.reader
```
