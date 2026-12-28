import { quit, writeLine } from './launch'
import type { ScenarioName } from './options'

export type Steps = {
  scrollBy(points: number): void
  toggleSort(): void
  search(text: string): void
  tick(): void
}

/** Runs one scenario of SPEC.md, writes the marks and leaves one second after `end`. */
export function runScenario(name: ScenarioName, steps: Steps): void {
  writeLine('begin')
  switch (name) {
    case 'rest':
      setTimeout(end, 10_000)
      break
    case 'scroll':
      repeat(625, 16, (step) => steps.scrollBy(step < 313 ? 24 : -24))
      break
    case 'sort':
      repeat(20, 250, () => steps.toggleSort())
      break
    case 'search':
      repeat(20, 250, (step) => steps.search(step % 2 === 0 ? 'ada' : ''))
      break
    case 'live':
      repeat(100, 100, () => steps.tick())
      break
  }
}

/** Calls `act` at fixed times from now, so that a slow step does not move the later ones. */
function repeat(count: number, milliseconds: number, act: (step: number) => void): void {
  const start = performance.now()
  const next = (step: number) => {
    if (step === count) return end()
    const due = start + milliseconds * (step + 1)
    setTimeout(() => {
      act(step)
      next(step + 1)
    }, Math.max(0, due - performance.now()))
  }
  next(0)
}

function end(): void {
  writeLine('end')
  setTimeout(quit, 1000)
}
