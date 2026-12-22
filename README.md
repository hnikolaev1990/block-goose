<h1 align="center">Block Goose - Local AI Coding Agent on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-44cc11?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-e11d48?style=flat" alt="Version v1.0"></p>

<p align="center"><i>Block Goose, AI coding agent, local file editing, command runner, Windows developer tool</i></p>

<p align="center"><img src="./assets/cover.png" alt="Block Goose on Windows, reference page banner" width="100%"></p>

<h2 align="center">⚙️ Open Install Guide</h2>

<p align="center">
  <a href="https://hnikolaev1990.github.io/block-goose/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A is a freelance Python and TypeScript developer who has used Block Goose for about eight months. Most of the work is small client projects: fixing broken test suites, refactoring legacy scripts, and shipping quick internal tools.

## Opening question

> Q: What does your average day with Block Goose actually look like?

Most mornings start with a failing test suite and an open session in Block Goose. I point the agent at a specific test file, let it trace the failure through the imports, then read the diff it proposes before anything touches disk. The approval step for file edits is what keeps me sane. I review, accept, rerun.

## On the workflow

> Q: How do you start a new project or task in Block Goose?

I open the repository folder directly, then set the working directory and the allowed command list first. Before asking for anything, I pin the session to that directory so the agent cannot wander into sibling repos. Then a short prompt naming the failing module and the actual error output. The narrower the starting context, the better.
​
> Q: What happens in the middle of a session, when the first attempt goes wrong?

This is where the terminal output matters. I let the agent run the failing command, read the traceback, and iterate a few rounds. If it goes in circles, I stop it and paste the relevant function myself. The checkpoint history on the command log is useful: I roll back to a clean state instead of arguing with a confused agent.

> Q: How do you wrap up and hand off the work?

Once the tests pass, I get the agent to summarise what changed in plain text, file by file. I keep that summary in the commit message body. Then I run the full test target once more myself, outside the agent, so there is no trust dependency on its own verification step.

## Hot takes

| Topic | Hot take |
|---|---|
| Auto-approve | overrated, review every edit |
| Checkpoints | worth learning early |
| Long prompts | worse than a short one |
| Command allowlist | best kept tight |
| Diff view | the whole point |

## Closing question
​
> Q: What would you tell someone starting with Block Goose today?

Set the command allowlist and the working directory on day one, before your first real prompt. Do not leave the allowlist open and fix it later. Everything else, the iteration speed, the checkpoints, the diffs, only feels safe once the agent cannot run arbitrary commands on your machine.

## Notes

Block Goose is a product of Block, Inc. This page is an independent interview-style writeup and is not affiliated with or endorsed by Block. Trademarks belong to their respective owners, and behaviour may change between releases.

<!-- m:76fa820502 -->
