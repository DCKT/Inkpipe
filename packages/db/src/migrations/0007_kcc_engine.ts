import { Effect } from "effect"
import { SqlClient } from "effect/sql"

export default Effect.gen(function* () {
  const sql = yield* SqlClient.SqlClient

  yield* sql`ALTER TABLE kcc_config ADD COLUMN engine TEXT NOT NULL DEFAULT 'kcc'`
  yield* sql`ALTER TABLE kcc_config ADD COLUMN rust_binary_path TEXT NOT NULL DEFAULT 'bin/kcc-rust'`
})
