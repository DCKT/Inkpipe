import { describe, expect, it } from "vitest"
import { cleanTitle, findBestMatch, trigramScore } from "./titleMatch"

describe("cleanTitle", () => {
  it("handles complex real-world titles", () => {
    expect(cleanTitle("[NoGroup] One Piece (2024) Vol. 1 Ch. 001 1080p.cbz")).toBe("One Piece")
    expect(cleanTitle("[Acme] Series Name - Volume 3 Chapter 7 720p (Digital).epub")).toBe(
      "Series Name",
    )
  })
})

// A download is filed under the Komga series its cleaned title matches.
describe("title noise and case", () => {
  it("drops a v01 marker, .cbr and .pdf and repeated spaces, and matches in any case", () => {
    expect(cleanTitle("Blue Box v01.cbr")).toBe("Blue Box")
    expect(cleanTitle("Blue   Box.PDF")).toBe("Blue Box")
    expect(trigramScore("BLUE BOX", "blue box")).toBe(1)
  })
})

describe("trigramScore", () => {
  it("returns high score for similar strings", () => {
    expect(trigramScore("One Piece", "One Piece")).toBe(1)
    expect(trigramScore("One Piece", "One Piece v2")).toBeGreaterThan(0.5)
    expect(trigramScore("Attack on Titan", "Attack on Titan")).toBe(1)
  })

  it("handles empty strings", () => {
    expect(trigramScore("", "")).toBe(1)
    expect(trigramScore("hello", "")).toBe(0)
    expect(trigramScore("", "hello")).toBe(0)
  })
})

describe("findBestMatch", () => {
  const seriesList = [
    {
      id: "1",
      name: "One Piece",
      booksCount: 107,
      metadata: { title: "One Piece" },
    },
    {
      id: "2",
      name: "Naruto",
      booksCount: 72,
      metadata: { title: "Naruto" },
    },
    {
      id: "3",
      name: "Attack on Titan",
      booksCount: 34,
      metadata: { title: "Attack on Titan" },
    },
  ]

  it("finds the best match above threshold", () => {
    const result = findBestMatch("One Piece", seriesList)
    expect(result).not.toBeNull()
    expect(result!.seriesId).toBe("1")
    expect(result!.seriesName).toBe("One Piece")
    expect(result!.booksCount).toBe(107)
    expect(result!.score).toBeGreaterThanOrEqual(0.4)
  })

  it("finds match even with noisy raw title", () => {
    const result = findBestMatch("[NoGroup] Naruto (2024) Vol. 12 Ch. 34 1080p.cbz", seriesList)
    expect(result).not.toBeNull()
    expect(result!.seriesId).toBe("2")
  })

  it("uses custom threshold", () => {
    const result = findBestMatch("[NoGroup] Attack on Titan.cbz", seriesList, 0.9)
    expect(result).not.toBeNull()
    expect(result!.seriesId).toBe("3")
  })
})
