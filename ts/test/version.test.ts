import { test } from "node:test";
import assert from "node:assert/strict";

import { version } from "../src/index.ts";

test("version is set", () => {
  assert.ok(version.length > 0);
});
