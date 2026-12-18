# Security and privacy policy

The SDCI asks people about their relationship. A privacy flaw here can hurt someone. Please report one privately so it can be fixed before it is described in public.

## What to report

Anything that lets one person learn more than the other agreed to, or that lets information leave the device. For example:

- one person's answers, wishes or guesses reachable after the handoff, through the screen, the keyboard, assistive technology, Back or a reload
- a way to tell who declined a decision
- anything written to disk, storage, a log or the network that the person did not approve
- an existing file replaced by a saved report or a blank form
- a saved report that contains more than the content both people approved, including in its metadata
- the artwork changing in response to an answer or a result

This covers the guided app in [`apps/desktop`](apps/desktop/README.md) and its Rust crates, and the offline assessment in [`01_Assessment`](01_Assessment/SDCI.html).

## How to report

Use GitHub's private vulnerability reporting for this repository: open the **Security** tab and choose **Report a vulnerability**. Only the maintainers can read what you send there.

Please include the version or commit, the operating system and browser or WebView version, and the steps to reproduce.

**Reproduce it with the fictional example or invented ratings.** Do not send real answers, diaries, screenshots of a real session or a saved report, even privately.

## What to expect

This is a research prototype maintained without a support team. Reports are read and answered as time allows. There is no bounty. If you would like to be credited when a fix is published, say so.

## Known limits, not vulnerabilities

The app states these before anyone answers. They are properties of a shared device, and reports about them cannot be fixed in software.

- A shared device cannot verify who is holding it.
- Someone can watch or photograph the screen.
- A midpoint can reveal a partner's score to someone who knows their own.
- The operating system may keep screenshots, page files, backups or dialog history.
- A saved PDF is an ordinary readable file. The app cannot recall it.

## Supported versions

| Version | Supported |
| --- | --- |
| 0.1.x | Yes. Development build |
