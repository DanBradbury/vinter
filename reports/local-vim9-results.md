# Local Vim9 plugin checkouts

2026-12-10T15:09:26Z · Vinter 0.8.0 · Ruby 3.3.6 · x64-mingw-ucrt

Tested local working trees. Checkouts with Vim file changes: colorful-windows.vim, copilot-chat.vim.

Physical lines include comments and blanks in .vim files with a vim9script declaration on line 1. Single-process wall time includes file reads and linting. Discovery and line counting are excluded. Findings are Vinter diagnostics.

| Checkout | Revision | Files | LOC | Seconds | LOC/s | Errors | Warnings | All findings |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| [DanBradbury/bluloco.vim](https://github.com/DanBradbury/bluloco.vim/tree/e51e859b000e04995d6eeb2abbf9a91cb0728d60) | e51e859b000e04995d6eeb2abbf9a91cb0728d60 | 2 | 293 | 0.0519 | 5642 | 0 | 0 | 8 |
| [DanBradbury/colorful-windows.vim](https://github.com/DanBradbury/colorful-windows.vim/tree/5cb22d5d45838a208fbfccfdd028ec4b8e556a1f) | 5cb22d5d45838a208fbfccfdd028ec4b8e556a1f | 2 | 188 | 0.1948 | 965 | 0 | 2 | 21 |
| [DanBradbury/copilot-chat.vim](https://github.com/DanBradbury/copilot-chat.vim/tree/c3414b8bd9ce610f239b23fd313602a7857bd8f9) | c3414b8bd9ce610f239b23fd313602a7857bd8f9 | 11 | 1370 | 0.4411 | 3106 | 0 | 2 | 111 |
| [DanBradbury/github-actions.vim](https://github.com/DanBradbury/github-actions.vim/tree/aff1b5c3925b0288dba9aeb5a6aa40ff2aaae231) | aff1b5c3925b0288dba9aeb5a6aa40ff2aaae231 | 3 | 416 | 0.2012 | 2067 | 0 | 0 | 36 |
| [DanBradbury/language-vim9](https://github.com/DanBradbury/language-vim9/tree/28d3207e56dc05a5e25ba92bc975b9fc3a39ca79) | 28d3207e56dc05a5e25ba92bc975b9fc3a39ca79 | 3 | 710 | 0.0534 | 13289 | 0 | 7 | 16 |
| [DanBradbury/prettyview.vim](https://github.com/DanBradbury/prettyview.vim/tree/07b852b6c9983813065a7fd3988bf24867d831bd) | 07b852b6c9983813065a7fd3988bf24867d831bd | 5 | 1927 | 0.8946 | 2154 | 0 | 0 | 0 |
| packview.vim | 66863d5a665d9a58aee11940c001d55f8d2b1ee2 | 3 | 841 | 0.8189 | 1027 | 0 | 5 | 109 |
| tokyonight.vim | fe18996fb27fb515bdaaf2883a98b514d7b30947 | 14 | 1988 | 0.6139 | 3238 | 1 | 5 | 84 |
| Total |  | 43 | 7733 | 3.2700 | 2365 | 1 | 21 | 385 |

## Vinter parser errors

- `tokyonight.vim/autoload/tokyonight/terminal.vim:3:7` Expected variable name: encodings
