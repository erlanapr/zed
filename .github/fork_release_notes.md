Zed 1.33.0 with a Git Graph that works like VS Code's Git Graph extension.

## Changes

- **Branch and tag labels in the Description column**: the separate Refs column is gone.
- **Filled commit dots**: the current commit (HEAD) has an outlined dot and a bold row.
- **Rounder, fuller curves** between lanes.
- **Branch filter**: a searchable, multi-select "All Branches" picker in the toolbar. Typing `mast` matches `master` and `origin/master`. **Show All** resets the filter.
- **Compare two commits**: click one commit, right-click another, then pick **Compare with &lt;sha&gt;**. Cmd-click on two commits also works. The comparison opens in Zed's own diff view.
- **Commit details below the list**, VS Code style: Commit, Parents, Author, Date and message on the left, changed files on the right. Drag the divider to resize. To get the side panel back, set `"git_graph": { "details_position": "right" }`.
- **File History sidebar**: right-click a file → **View File History** opens a sidebar listing that file's commits. Clicking one shows that file's changes in the editor while the sidebar stays open.
- **Open File button** on tabs showing a file at an older commit (opened from a commit or from blame): it opens the current version of that file in your project.
- **Uncommitted Changes row** at the top of the graph and of File History whenever you have changes. Click it to see the changed files, or compare it with any commit.
- **One chip for a branch and its remote**: when `main` and `origin/main` point to the same commit they show as `main │ origin`.
- **Column layout is remembered**: widths and hidden columns carry over to every graph you open.
- **Inline blame on uncommitted lines** shows `You • Uncommitted changes` instead of nothing.
- **Open Recent (Ctrl-R) → New Window** switches to the window that already has the project open instead of opening a second one.
- **Git panel count badge** stays visible while the panel is open.
- **Search** also matches branch and tag names.
- **Custom git commands** from `tasks.json` (tag `git-command`) appear in the commit menu without a "Custom Commands" heading.
- **Git panel** sections are named "Staged Changes" / "Changes".

## Install

These builds are not signed by Zed Industries. Turn off auto-update so the official Zed doesn't replace them: add `"auto_update": false` to `settings.json`. To go back, reinstall Zed from zed.dev.

### macOS (Apple Silicon, macOS 12+)

1. Download the `…-macos-arm64.dmg` and open it.
2. Drag **Zed** onto **Applications**. This replaces the official Zed. Without admin rights, drag it into the Applications folder in your home folder instead.
3. The app is ad-hoc signed, not notarized. The first time you open it, right-click `Zed.app`, choose **Open**, then confirm.

### Windows (x86_64)

1. Download and run the `…-windows-x86_64-setup.exe`.
2. The installer is unsigned. If SmartScreen warns, click **More info**, then **Run anyway**.

### Linux (x86_64, including Arch)

Built on Ubuntu 24.04. It needs glibc 2.39 or newer, which current Arch, Fedora 40+ and Ubuntu 24.04+ have.

```sh
mkdir -p ~/.local/bin ~/.local/share/applications
tar -xzf Zed-*-linux-x86_64.tar.gz -C ~/.local
ln -sf ~/.local/zed.app/bin/zed ~/.local/bin/zed
desktop=~/.local/share/applications/dev.zed.Zed.desktop
cp ~/.local/zed.app/share/applications/dev.zed.Zed.desktop "$desktop" 2>/dev/null \
  || cp ~/.local/zed.app/share/applications/zed.desktop "$desktop"
sed -i "s|Icon=zed|Icon=$HOME/.local/zed.app/share/icons/hicolor/512x512/apps/zed.png|g; s|Exec=zed|Exec=$HOME/.local/zed.app/bin/zed|g" "$desktop"
```

Then run `zed` or open Zed from your app launcher.

Arch needs `vulkan-icd-loader` plus the Vulkan driver for your GPU (`vulkan-radeon`, `vulkan-intel` or `nvidia-utils`).

Source: [`vscode-git-graph`](https://github.com/erlanapr/zed/tree/vscode-git-graph) ([diff vs v1.33.0](https://github.com/erlanapr/zed/compare/v1.33.0...vscode-git-graph)).
