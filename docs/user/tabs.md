# Tabs

A window can hold several tabs. Each tab is a terminal of its own, with
its own shell, history, selection, search, vi mode and hints; only the
tab shown is drawn, and the others keep running.

## Opening, switching and closing

| Shortcut | Action |
| --- | --- |
| Ctrl+Shift+T | New tab after the one shown, in its current directory |
| Ctrl+Shift+W | Close the tab shown |
| Ctrl+Tab, Ctrl+PageDown | Next tab |
| Ctrl+Shift+Tab, Ctrl+PageUp | Previous tab |
| Alt+1 … Alt+9 | Go to the first to ninth tab (past the last, the last one) |
| Ctrl+Shift+PageUp / PageDown | Move the tab shown left or right |

All of them can be changed or unbound; see [Keybinds](keybinds.md) for the
action names (`new_tab`, `close_tab`, `next_tab`, `previous_tab`,
`move_tab_left`, `move_tab_right`, `tab_1` to `tab_9`). Unbind the Alt keys
if a program needs Alt+digit:

```toml
[keybinds]
tab_1 = []
tab_2 = []
```

With the mouse, on the tab bar:

- click a tab to show it,
- middle click a tab to close it,
- drag a tab left or right to move it,
- click `+` to open a tab,
- turn the wheel to go through the tabs.

A new tab opens in the directory of what runs in the foreground of the tab
shown, as a new window does (Ctrl+Shift+N): the shell's, or that of the
program it runs. It runs `terminal.shell`, even in a window opened with a
command (`jotty -e`).

When the shell of a tab exits, the tab closes; when the last tab closes,
so does the window. Closing a tab in which a program still runs asks
first, and so does closing a window with such a tab, unless
`window.confirm_close` is off.

## The tab bar

Each tab shows the title its program set (as shells do with their prompt,
and programs such as Vim), or the name of the program in its foreground
when it set none. A tab that had output while it wasn't shown gets a
square before its title, until it is shown. The window's title is the
title of the tab shown.

| Key | Default | Description |
| --- | --- | --- |
| `tab_bar` | `"auto"` | When to show the bar: `"auto"` once the window has two tabs, `"always"`, or `"never"`; the keys still switch tabs without it |
| `tab_bar_position` | `"top"` | `"top"` or `"bottom"` |

```toml
[window]
tab_bar = "always"
tab_bar_position = "bottom"
```

The bar takes its colors from the theme: the tab shown has the window's
background and foreground, with a line in palette color 4 (blue) along the
side away from the terminal, the bar a shade between the background and
the foreground, and the mark of new output palette color 3 (yellow). Both
options apply to open windows when the config is reloaded.

## Limits

- Tabs can't be dragged out of their window or into another one.
- When the tabs don't fit, they shrink to a few cells and the last ones
  are left out of the bar; the keys still reach them.
- Desktop notifications, the bell and finished-command notifications of a
  tab not shown are handled as those of the window: they show only while
  the window isn't focused.
- Windows opened by another jotty with [single instance](single-instance.md)
  are windows, not tabs.
