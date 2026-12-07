---
name: alcove-page
description: Set up Alcove for Claude Code and publish or update this repo's Alcove page, "Time Tracker in C4". Use when the Alcove tools are missing from a session, when asked to change, preview or republish the C4 diagrams or the "How it works" explainer, or when the built-in browser keeps asking to read or run JavaScript on alcove.chudmax.
---

# Alcove, for time-tracker

Alcove is private page hosting on the home network. It runs on the host
`chudmax` and answers at http://alcove.chudmax:8090, so it only works from
that network. Pages Claude makes go there, never to claude.ai.

The plugin's own skill, `alcove:alcove`, has the general rules for publishing
and sharing. This skill covers two things it does not: how the plugin gets
onto a machine, and how this repo's page is kept.

## This repo's page

| | |
| --- | --- |
| Title | Time Tracker in C4 |
| Page id | `3x2dcvuca4eq5y2x` |
| Link | http://3x2dcvuca4eq5y2x.alcove.chudmax:8090/ |
| Source | `.claude/alcove/time-tracker-c4.html` (one file, nothing else is published) |

The first tab, "How it works", is a prose explainer: why the app is called a
Time Carburetor, the three dials, and a bench where you move the day and the
hours and watch the pace needle. The other six tabs are C4 views (context,
containers, three component views, one dynamic view). They are not drawings:
the page holds an element catalogue `E` and a `VIEWS` object, and elkjs 0.9.3
from cdn.jsdelivr.net lays them out in the browser.

## Change the page

1. Edit `.claude/alcove/time-tracker-c4.html`.
2. Preview it with `preview_start {name: "alcove-page"}` (defined in
   `.claude/launch.json`; it serves `.claude/alcove` on port 8791), then open
   `http://localhost:8791/time-tracker-c4.html`. Do not open the file
   directly: that preview has no network, elkjs cannot load, and every
   diagram shows its fallback message.
3. Check it there:
   - "How it works" opens first and the bench answers. The bench is July
     2026 and opens on day 8. Set "Billable hours logged so far" to 10.5 (it
     opens at 46): it must read 6 weekdays, 48 h expected, 37.5 hours behind.
     That is the brain's own test case, `test_monthly_target_computation` in
     `brain/src/lib.rs`. The rule it tests is `compute_target` in
     `brain/src/targets.rs`.
   - Each of the six diagram tabs draws, with no console errors.
   - At 375 px wide the page does not scroll sideways.
   - Light and dark both read well.
4. Publish with `publish_page`: `path` is the absolute path of the file and
   `page_id` is `3x2dcvuca4eq5y2x`. With the id the link stays the same.
   Without it Alcove makes a second page.
5. Confirm the live copy is the file you tested. This compares bytes and
   needs no browser:

   ```bash
   curl -s http://3x2dcvuca4eq5y2x.alcove.chudmax:8090/ | shasum -a 256
   ```

   ```bash
   shasum -a 256 .claude/alcove/time-tracker-c4.html
   ```

   The two sums must match.

Open the live page in the browser pane only when the owner wants to look at
it there, or when the change adds a new outside host for a script, style or
font. Alcove blocks every host that `page_rules` does not list and localhost
blocks nothing, so that one case can pass locally and fail live.

### Things that have gone wrong before

- `elk.layered.considerModelOrder.strategy` makes elkjs 0.9.3 throw when two
  sibling boundaries are joined by an edge. It took down the Android view.
  Leave it out. The page tries its tuned layout options first and falls back
  to the plain ones.
- Measure a node with `offsetWidth` and `offsetHeight`. `getBoundingClientRect`
  is scaled by CSS zoom and gives narrow, tall edge labels.
- The bench copies the pace rule from `brain/src/targets.rs`: 8 hours for each
  weekday up to today, and entries dated in the future are not counted. If
  the brain's rule changes, change the bench in the same piece of work.
- The page states facts about the code (file names, exports, line counts, the
  months in the rolling comp). Read the code again before you change what the
  page says about it.

## Get Alcove onto a machine

These steps are the owner's. They download a file and change Claude Code's
configuration, so run them only when the owner asks for that in the session.
Otherwise show the owner the commands.

You need to be on the home network, Node 20 or later on your PATH, and
`alcove-plugin.zip`. The zip comes from Alcove itself: open
http://alcove.chudmax:8090 and use "Set up Claude" in the gallery. Safari
unzips downloads by itself, which breaks the first command: turn off "Open
safe files after downloading" in its General settings, or use another
browser.

Then, on macOS or Linux:

```bash
Z=~/Downloads/alcove-plugin.zip; test -f "$Z" && mkdir -p ~/.local/share/alcove && rm -rf ~/.local/share/alcove/alcove-plugin && unzip -q "$Z" -d ~/.local/share/alcove && rm "$Z"
```

```bash
claude plugin marketplace add ~/.local/share/alcove/alcove-plugin
```

```bash
claude plugin install alcove@urmanac
```

What that leaves behind:

- The plugin in `~/.local/share/alcove/alcove-plugin`. Claude Code runs it
  from that folder, so keep the folder.
- Two entries in `~/.claude/settings.json`: `"alcove@urmanac": true` under
  `enabledPlugins`, and `urmanac` under `extraKnownMarketplaces`, pointing at
  that folder.

A session that was already running does not see the plugin. Restart the
session, or run `/reload-plugins` in a terminal session.

Check it:

```bash
claude plugin list
```

`alcove@urmanac` must show as enabled. Inside a session the tools are
`mcp__plugin_alcove_alcove__publish_page`, `list_pages`, `page_rules` and
`change_page`. They may be deferred: load them with ToolSearch.

The plugin has three parts: the Alcove tools (a Node program), the
`alcove:alcove` skill, and a hook that refuses the built-in Artifact tool.
The hook does not block claude.ai connectors such as Claude Docs, so do not
send a page or its content through one of those either.

To update, download the zip again, run the first command again, and reload
the plugins. The plugin's own README, in
`~/.local/share/alcove/alcove-plugin/plugin/README.md`, has the Windows and
WSL commands and what happens once Alcove asks for sign-in.

## When the Alcove tools are missing

Check in this order:

1. `claude plugin list`. Is `alcove@urmanac` there and enabled?
2. `~/.claude/settings.json`. Are both entries above still in it? On
   6 December 2026 the whole file was replaced by a fragment that held only
   permissions, and the plugin vanished from the next session. Putting the
   entries back and restarting fixed it. If an entry is gone, tell the owner
   which one. Do not write `~/.claude/settings.json` yourself and do not hand
   over a fragment: give the owner one complete merged file to copy (see the
   end of "Permissions"), then restart the session.
3. Enabled on disk but no tools in the session: the session started before
   the plugin was enabled. Restart the session.
4. `node --version` gives 20 or later, and
   `~/.local/share/alcove/alcove-plugin` still exists.
5. `curl -sI http://alcove.chudmax:8090` answers. If it does not, the machine
   is off the home network.

## Permissions: three separate places

Each of these can ask for approval, and none of them covers the others.

1. **Permission rules** in `~/.claude/settings.json`. The rule
   `mcp__plugin_alcove_alcove__*` under `permissions.allow` lets the Alcove
   tools run without a prompt.
2. **Auto mode** in the same file. `autoMode.environment` names
   `alcove.chudmax` as a trusted internal domain and `autoMode.allow` covers
   publishing there. These are read only while a session is in auto mode.
3. **The desktop app's browser pane.** It keeps its own approvals for each
   site, in the app's own preferences and not in `settings.json`. No
   permission mode covers it, Bypass permissions included. It asks one
   question for reading a page and another for running JavaScript on it.
   Each Alcove page has its own address (`<page id>.alcove.chudmax:8090`),
   so each page counts as a new site. The JavaScript prompt says the site is
   on a private network and offers only "Deny" and "Allow once", so it comes
   back on every JavaScript call. The read prompt is separate. The app may
   remember a read approval for a page, so do not count on seeing that
   prompt, and do not treat its absence or its return as a fault.

So a prompt to "read content from" or "execute JavaScript on" an Alcove page
means nothing is broken in `settings.json`, and no edit there will stop it.
The prompt says how to stop it: add the page's origin, for example
`http://3x2dcvuca4eq5y2x.alcove.chudmax:8090`, to Allowed sites in the
desktop app's Settings.

**The owner has decided not to do that** (6 December 2026). Approving each
look at a published page is how this is meant to work. Do not suggest
Allowed sites again, and do not look for a way around the prompt, with
another browser or any other tool. What follows from that:

- Publishing itself is not asked about while the permission rule in place 1
  is there. Without that rule it depends on the permission mode: the default
  mode asks, auto mode goes by `autoMode.allow` in place 2, and Bypass
  permissions does not ask.
- Every JavaScript call on the generated subdomain is one approval for the
  owner, and a read may be one too. Each step of a `browser_batch` counts as
  its own call. A check written as ten small calls is ten interruptions.
- Do the looking on localhost, which is not asked about, and confirm the
  live copy by checksum as in step 5 above. That check does not go through
  the browser pane, so the pane does not ask. It runs through Bash and
  follows the session's normal permission rules. It shows only that the
  published bytes are the file you tested. It is not a look at the page.
- When a look at the real host is needed, it goes through the pane and the
  owner's approval. Say so before the first call, and put the whole check
  into as few calls as you can.
- A new page gets a new subdomain, so the owner is asked about it from the
  first call on.

All three places belong to the owner. Claude does not change its own
permissions. For `settings.json`, give the owner a complete file to copy,
never a fragment to merge. That file holds home paths and network
addresses: remove it once the owner has copied it, and never commit it. Do
not edit the app's preferences file.

## In git

Three files under `.claude/` are tracked, because CLAUDE.md and this skill
depend on them: this skill, the page source
`.claude/alcove/time-tracker-c4.html`, and `.claude/launch.json`. A worktree
or a fresh clone gets them with the rest of the repo.

`.gitignore` keeps the machine-local files out: `.claude/worktrees/`,
`.claude/settings.local.json` and any `.claude/*.restored.json` hand-over
copy of the owner's settings. Both GitHub remotes are public, so run
`git status` before a commit and stage only what you mean to. Commit only
when the owner asks, and commit the page source in the same piece of work
as the publish, so the tracked file is the one that is live.
