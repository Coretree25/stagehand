<h1 align="center">Stagehand - Natural Language Browser Automation on Windows 10/11</h1>
​
<p align="center"><img src="https://img.shields.io/badge/Status-Stable-3fb950?style=flat&labelColor=24292e" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-dc2626?style=flat&labelColor=24292e" alt="Release 2026"></p>

<p align="center"><i>Stagehand, browser automation, QA testing, natural language actions, Windows</i></p>

<p align="center"><img src="./assets/cover.png" alt="Stagehand on Windows, reference page banner" width="100%"></p>

<h2 align="center">💾 Setup and Launch</h2>

<p align="center">
  <a href="https://coretree25.github.io/stagehand/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user
​
A senior QA engineer at a mid-sized SaaS company, using Stagehand for about two years to build and maintain regression suites for a customer portal. Previously wrote Selenium and Playwright scripts by hand.

## Opening question

> Q: Walk me through a typical day with Stagehand.

Answer: I open the suite I keep for the customer portal and run the smoke set first. Most of my time is spent extending it, so I write an instruction like "log in and add a seat" and Stagehand resolves the steps on the live page. I review the generated actions, adjust anything brittle, and rerun.

## On the workflow

> Q: How do you start a new test project in Stagehand?

Answer: I create a project, point the recorder at the staging URL, and capture the flow once while narrating what I am doing. Stagehand turns that session into a first draft I can edit. Getting the draft from recording instead of writing selectors by hand is where I save the most time.

> Q: What does the middle of a session actually look like?

Answer: Lots of small loops. I open the action editor, tweak an assertion, run that single block, watch the trace pane, repeat. When a natural-language step resolves the wrong element, the locator review view shows what Stagehand picked, so I can tighten the wording or pin a selector.

> Q: How do you wrap up and deliver the work?

Answer: I run the full suite headless, then export the results as a JUnit report our CI ingests. The runner's failure summary highlights the exact step and captured screenshot, so I attach that to the pull request. Most evenings end with a clean run and a report I actually trust.

## Hot takes

| Topic | Hot take |
|-------|----------|
| Recording | worth learning early |
| Selectors | pin only when it breaks |
| Assertions | overrated in 2024 |
| Headless | best kept at defaults |
| Reports | keep them boring |

## Closing question

> Q: What would you tell someone starting with Stagehand today?

Answer: Turn on the step trace pane from day one and leave it on. Watching how Stagehand resolves each natural-language action teaches you what wording it handles well faster than any documentation. I still run with it open every session, and it is the single habit that made me productive.
​
## Notes
​
Stagehand is a product of its respective vendor. Windows is a trademark of Microsoft Corporation. Feature availability and behaviour may vary by Stagehand version, so confirm specifics against the current release notes.

<!-- m:b91c90cd1d -->
