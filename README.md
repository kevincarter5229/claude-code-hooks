<h1 align="center">Claude Code Hooks - Lifecycle Automation Tool on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2ea44f?style=flat&labelColor=1f2328" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-23a5d5?style=flat&labelColor=1f2328" alt="Version 2026.1"></p>

<p align="center"><i>Claude Code Hooks, lifecycle automation, shell command triggers, edit hooks, prompt hooks</i></p>

<p align="center"><img src="./assets/cover.png" alt="Claude Code Hooks on Windows, reference page banner" width="100%"></p>

<h2 align="center">💻 Download for Windows 10/11</h2>

<p align="center">
  <a href="https://kevincarter5229.github.io/claude-code-hooks/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A build engineer at a small studio, using Claude Code Hooks for about eight months to run formatting, linting and guard checks around every Claude Code session on a Windows workstation.

## Opening question

> Q: What does Claude Code Hooks actually do in your day to day?
​
It sits between Claude Code and the shell. I registered a PostToolUse hook on file edits, so every write runs my formatter and a quick syntax check before I see the diff. If the check fails, the hook exits non-zero and Claude sees the error and corrects itself. That loop alone saves me a dozen manual passes a day.
​
## On the workflow

> Q: How do you start a project with it?

I keep a small JSON settings file per repo and point hooks at scripts under `.claude/hooks`. The hook runner reads that file on session start, so a fresh clone picks up the same rules without me touching anything. I check the hook list in the `/hooks` menu to confirm everything loaded before the first prompt.

> Q: What happens in the middle of a long working session?

Mostly interception. A PreToolUse hook on Bash blocks `rm -rf` and anything touching my release folder, returning a block reason that Claude reads and reroutes around. For prompts, a UserPromptSubmit hook stamps the session ID into a scratch log, which is handy when I need to trace why a command ran.

> Q: And how do you wrap up or hand off?

I run the hook logs through a small script that writes a session summary next to the diff, so whoever reviews gets the commands, exit codes and durations. Before committing I trigger the Stop hook manually through a scratch script to re-run the full pre-commit chain one last time.

## Hot takes

| Topic | Hot take |
|---|---|
| Exit codes | Non-zero exit is the whole design, use it everywhere |
| Block reasons | Best kept short and specific |
| Glob matchers | Worth learning early |
| Hook scripts | Keep them out of the repo root |
| Timeouts | Overrated as a safety net |
​
## Closing question

> Q: What would you tell someone starting with Claude Code Hooks today?

Adopt fail-closed from day one: make the hook script exit non-zero on any unexpected condition, not just on a failed check. It feels harsh for the first week, then you realise a silently skipped hook is worse than a blocked edit. Set your timeout on every hook entry too.

## Notes

Claude Code and Claude are trademarks of Anthropic. Claude Code Hooks is an independent tool for hooking Claude Code lifecycle events and is not affiliated with or endorsed by Anthropic. Windows is a trademark of Microsoft Corporation.

<!-- m:13d097b3c9 -->

