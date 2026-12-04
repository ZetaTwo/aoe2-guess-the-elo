import { readdirSync } from 'node:fs'
import { readFile } from 'node:fs/promises'
import { fileURLToPath } from 'node:url'
import { expect, test } from '@playwright/test'

// The first local test replay (testdata/*.aoe2record, not committed): none in CI.
const testdata = fileURLToPath(new URL('../../testdata/', import.meta.url))
const replays = readdirSync(testdata)
  .filter((name) => name.endsWith('.aoe2record'))
  .sort()
const replay = replays.length > 0 ? testdata + replays[0] : null

test.beforeEach(async ({ page }) => {
  // The site makes no requests of its own beyond the page's files: block everything else.
  await page.route(/^(?!http:\/\/127\.0\.0\.1:4173\/)/, (route) => route.abort())
})

test('anonymizes a replay and offers the replay and the answers', async ({ page }) => {
  test.skip(replay === null, 'no test replays in testdata/')
  await page.goto('/')
  await expect(page.getByRole('heading', { name: 'AoE2 Guess the Elo' })).toBeVisible()

  await page.getByTestId('replay-input').setInputFiles(replay!)
  await expect(page.getByText(/^Done: guess-the-elo-[0-9a-f]{6}$/)).toBeVisible()

  await page.getByText('Show the answers (spoiler)').click()
  const rows = page.getByTestId('answers').locator('tbody tr')
  await expect(rows.first()).toContainText('Player 1')
  expect(await rows.count()).toBeGreaterThanOrEqual(2)

  const replayDownload = page.waitForEvent('download')
  await page.getByTestId('download-replay').click()
  const replayFile = await replayDownload
  expect(replayFile.suggestedFilename()).toMatch(/^guess-the-elo-[0-9a-f]{6}\.aoe2record$/)
  const bytes = await readFile((await replayFile.path())!)
  // A chapter starts with the header's end offset, inside the file.
  const headerEnd = bytes.readUInt32LE(0)
  expect(headerEnd).toBeGreaterThan(8)
  expect(headerEnd).toBeLessThan(bytes.length)

  const answersDownload = page.waitForEvent('download')
  await page.getByTestId('download-answers').click()
  const answersFile = await answersDownload
  expect(answersFile.suggestedFilename()).toMatch(/^guess-the-elo-[0-9a-f]{6}-answers\.md$/)
  const markdown = await readFile((await answersFile.path())!, 'utf8')
  expect(markdown).toContain('# Guess the Elo: answers')
  expect(markdown).toContain('| Player 1 |')
  expect(markdown).toMatch(/\]\(https:\/\/www\.aoe2insights\.com\/user\/\d+\/\)/)
})

test('shows an error for a file that is not a replay', async ({ page }) => {
  await page.goto('/')
  await page.getByTestId('replay-input').setInputFiles({
    name: 'broken.aoe2record',
    mimeType: 'application/octet-stream',
    buffer: Buffer.from('not a replay')
  })
  await expect(page.getByRole('alert')).toContainText(
    'Could not anonymize broken.aoe2record: not a readable replay'
  )
})
