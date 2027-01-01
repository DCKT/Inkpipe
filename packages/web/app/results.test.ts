import { Option } from "effect"
import { describe, expect, test } from "vitest"

import {
  computeMatches,
  formatRelativeTime,
  isAllSelected,
  matchLabel,
  saveLabel,
  selectedItems,
  setItems,
  init,
  SaveState,
} from "./results"
import { makeResult, makeSeries } from "./resultsFixtures"

describe("formatRelativeTime", () => {
  const now = Date.parse("2026-06-15T12:00:00.000Z")
  const ago = (ms: number) => new Date(now - ms).toISOString()
  const SECOND = 1000
  const MINUTE = 60 * SECOND
  const HOUR = 60 * MINUTE
  const DAY = 24 * HOUR

  test("gives a full date for the tooltip", () => {
    const result = formatRelativeTime(now, ago(DAY))
    expect(Option.isSome(result) && result.value.full.length > 0).toBe(true)
  })

  test("a missing or garbage date shows nothing", () => {
    expect(formatRelativeTime(now, null)).toStrictEqual(Option.none())
    expect(formatRelativeTime(now, "not a date")).toStrictEqual(Option.none())
  })
})

describe("computeMatches", () => {
  const berserk = makeResult({ guid: "a", title: "Berserk v05 [Group]" })
  const unrelated = makeResult({ guid: "b", title: "Completely Different Series v01" })

  test("is empty until series are known", () => {
    expect(computeMatches([berserk], [])).toStrictEqual({})
  })

  test("maps guids to their best series, skipping items with no good match", () => {
    const matches = computeMatches([berserk, unrelated], [makeSeries()])
    expect(Object.keys(matches)).toStrictEqual(["a"])
    expect(matches["a"]?.seriesId).toBe("s1")
  })
})

describe("labels", () => {
  test("matchLabel pluralises books", () => {
    const base = { seriesId: "s", seriesName: "Berserk", score: 0.9, booksCount: 41 }
    expect(matchLabel(base)).toBe("In Komga · Berserk · 41 books")
    expect(matchLabel({ ...base, booksCount: 1 })).toBe("In Komga · Berserk · 1 book")
  })

  test("saveLabel covers every state", () => {
    expect(saveLabel(Option.none())).toBe("Save to AllDebrid")
    expect(saveLabel(Option.some(SaveState.Saving()))).toBe("Saving to AllDebrid…")
    expect(saveLabel(Option.some(SaveState.Saved()))).toBe("Saved to AllDebrid")
    expect(saveLabel(Option.some(SaveState.Failed({ reason: "no key" })))).toBe("no key")
    expect(saveLabel(Option.some(SaveState.Failed({ reason: "" })))).toBe(
      "Failed to save to AllDebrid",
    )
  })
})

describe("selection helpers", () => {
  const a = makeResult({ guid: "a" })
  const b = makeResult({ guid: "b" })

  test("selectedItems follows the list's order, not the click order", () => {
    const model = { ...setItems(init(), [a, b], 0), selected: ["b", "a"] }
    expect(selectedItems(model).map((i) => i.guid)).toStrictEqual(["a", "b"])
  })

  test("isAllSelected is false for an empty list", () => {
    expect(isAllSelected(init())).toBe(false)
  })
})
