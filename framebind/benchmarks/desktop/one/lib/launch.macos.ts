import { quitApp } from 'one/desktop'
import { FileHandle, ProcessInfo } from 'one/macos/Foundation'

export const launchArguments: readonly string[] = ProcessInfo.processInfo.arguments.slice(1)

// `console.log` of a release app does not go to standard output, so the marks use Foundation's handle, unbuffered.
export function writeLine(text: string): void {
  FileHandle.standardOutput.write(new TextEncoder().encode(`${text}\n`).slice().buffer)
}

export function quit(): void {
  quitApp()
}
