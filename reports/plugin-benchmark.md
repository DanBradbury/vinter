# Vinter plugin benchmark

2026-12-02T16:49:19Z · Vinter 0.7.0 · Ruby 4.0.6 · arm64-darwin25

All 44 plugins had more than 10 GitHub stars at selection time. Vinter source revision: `a543b0f`. Timings for the original 41 checkouts come from the preceding full run.

Physical lines include comments and blanks in .vim files with a vim9script declaration on line 1. Single-process wall time includes file reads and linting. Discovery and line counting are excluded. Findings are Vinter diagnostics.

| Checkout | Stars | Revision | Files | LOC | Seconds | LOC/s | Errors | Warnings | All findings |
|---|---:|---|---:|---:|---:|---:|---:|---:|---:|
| [yegappan/lsp](https://github.com/yegappan/lsp/tree/dbd22f8cb72634b2e1f8aafb4cfcfd66d95334ff) | 792 | dbd22f8cb72634b2e1f8aafb4cfcfd66d95334ff | 43 | 25159 | 67.3148 | 374 | 5 | 41 | 1673 |
| [girishji/vimcomplete](https://github.com/girishji/vimcomplete/tree/9ee70e58373bb7fa0219db8cb04dddfec149db4f) | 180 | 9ee70e58373bb7fa0219db8cb04dddfec149db4f | 15 | 2235 | 6.0356 | 370 | 0 | 2 | 257 |
| [vim-fuzzbox/fuzzbox.vim](https://github.com/vim-fuzzbox/fuzzbox.vim/tree/d757bb71d33e9a754edc9588b315cee173584b07) | 167 | d757bb71d33e9a754edc9588b315cee173584b07 | 41 | 5932 | 13.4115 | 442 | 0 | 10 | 859 |
| [DanBradbury/copilot-chat.vim](https://github.com/DanBradbury/copilot-chat.vim/tree/c7342e476e562282a11b683705c773a9fc49c505) | 135 | c7342e476e562282a11b683705c773a9fc49c505 | 11 | 1374 | 3.3943 | 405 | 0 | 2 | 112 |
| [bfrg/vim-jqplay](https://github.com/bfrg/vim-jqplay/tree/968b06d95879e7fbd135b862cd4755d1e1b9a10b) | 125 | 968b06d95879e7fbd135b862cd4755d1e1b9a10b | 2 | 355 | 0.6560 | 541 | 0 | 0 | 17 |
| [monkoose/vim9-stargate](https://github.com/monkoose/vim9-stargate/tree/b87f9e6f534de5cc261205f6fc7716ec1af28e3a) | 124 | b87f9e6f534de5cc261205f6fc7716ec1af28e3a | 6 | 877 | 1.5581 | 563 | 0 | 8 | 68 |
| [girishji/scope.vim](https://github.com/girishji/scope.vim/tree/40d5dd6b103a1405c562c2361b43f68cf326e4b6) | 89 | 40d5dd6b103a1405c562c2361b43f68cf326e4b6 | 6 | 1791 | 5.0903 | 352 | 0 | 1 | 176 |
| [habamax/vim-dir](https://github.com/habamax/vim-dir/tree/9f9aff84d664906f6224b80233910ec5bd498060) | 78 | 9f9aff84d664906f6224b80233910ec5bd498060 | 15 | 2643 | 6.4396 | 410 | 0 | 0 | 309 |
| [girishji/devdocs.vim](https://github.com/girishji/devdocs.vim/tree/798cc7d26db27906526345af65d900887b9d4160) | 71 | 798cc7d26db27906526345af65d900887b9d4160 | 8 | 902 | 2.5980 | 347 | 0 | 5 | 98 |
| [Eliot00/git-lens.vim](https://github.com/Eliot00/git-lens.vim/tree/6c22e05c3e43bbe6e2cdc02bbc2978886e50e27c) | 69 | 6c22e05c3e43bbe6e2cdc02bbc2978886e50e27c | 2 | 360 | 0.9208 | 391 | 0 | 0 | 19 |
| [girishji/autosuggest.vim](https://github.com/girishji/autosuggest.vim/tree/cef62ad9e29a0516aa3933e3c896c9f9c60bb70b) | 62 | cef62ad9e29a0516aa3933e3c896c9f9c60bb70b | 3 | 879 | 2.2159 | 397 | 0 | 0 | 122 |
| [bfrg/vim-qf-preview](https://github.com/bfrg/vim-qf-preview/tree/4e6a43ddbab7ebf3c586734727b1ef75155d4c3b) | 55 | 4e6a43ddbab7ebf3c586734727b1ef75155d4c3b | 2 | 289 | 1.1375 | 254 | 0 | 2 | 5 |
| [girishji/vimsuggest](https://github.com/girishji/vimsuggest/tree/540a417aa9339ed33f0533a1937f6f5d3ba417cf) | 53 | 540a417aa9339ed33f0533a1937f6f5d3ba417cf | 9 | 2916 | 7.5526 | 386 | 6 | 0 | 347 |
| [ubaldot/vim-replica](https://github.com/ubaldot/vim-replica/tree/22af3c7aea32c3fbc00a7a3835f5b959cd7239f8) | 31 | 22af3c7aea32c3fbc00a7a3835f5b959cd7239f8 | 13 | 2963 | 6.4911 | 456 | 0 | 9 | 130 |
| [habamax/vim-shout](https://github.com/habamax/vim-shout/tree/df63145b05c73e610739a2ebce4280a5389e7794) | 30 | df63145b05c73e610739a2ebce4280a5389e7794 | 4 | 424 | 0.6044 | 702 | 0 | 0 | 53 |
| [bfrg/vim-qf-diagnostics](https://github.com/bfrg/vim-qf-diagnostics/tree/58885da2da4ca8ff84ca2fd4e9657037a1d95c88) | 29 | 58885da2da4ca8ff84ca2fd4e9657037a1d95c88 | 4 | 732 | 1.8419 | 397 | 0 | 0 | 14 |
| [lacygoill/vim9asm](https://github.com/lacygoill/vim9asm/tree/8c06600d322387d557bcf0184a125fb3b9b97f47) | 24 | 8c06600d322387d557bcf0184a125fb3b9b97f47 | 7 | 814 | 1.2628 | 645 | 0 | 8 | 11 |
| [chrispane11/miniterm.vim](https://github.com/chrispane11/miniterm.vim/tree/a60ac0e0c493df2f3ce349b0743659cafaf27121) | 24 | a60ac0e0c493df2f3ce349b0743659cafaf27121 | 2 | 225 | 0.4696 | 479 | 0 | 0 | 10 |
| [ycm/poplar.vim](https://github.com/ycm/poplar.vim/tree/9ad8dafed196030c9cca73fbeeefce3b927f8a77) | 23 | 9ad8dafed196030c9cca73fbeeefce3b927f8a77 | 7 | 1728 | 4.7068 | 367 | 0 | 0 | 46 |
| [Eliot00/auto-pairs](https://github.com/Eliot00/auto-pairs/tree/90b7d76c93dd9996bc6f677b11b6379340ba5dfb) | 23 | 90b7d76c93dd9996bc6f677b11b6379340ba5dfb | 2 | 104 | 0.2184 | 476 | 0 | 0 | 4 |
| [girishji/vimbits](https://github.com/girishji/vimbits/tree/94576fb985dc6d2ceef228ce1c597fe50e5430e0) | 22 | 94576fb985dc6d2ceef228ce1c597fe50e5430e0 | 7 | 530 | 1.8325 | 289 | 0 | 0 | 79 |
| [lifepillar/vim-zeef](https://github.com/lifepillar/vim-zeef/tree/803b0ffa8e1541bc45a8ff70a9dda7b48ca5e6b7) | 22 | 803b0ffa8e1541bc45a8ff70a9dda7b48ca5e6b7 | 1 | 877 | 1.7485 | 502 | 0 | 1 | 100 |
| [girishji/easyjump.vim](https://github.com/girishji/easyjump.vim/tree/7be7e1b6e8000971d0f6ef9e8480f86094f56635) | 19 | 7be7e1b6e8000971d0f6ef9e8480f86094f56635 | 1 | 262 | 1.0848 | 242 | 0 | 0 | 46 |
| [lacygoill/vim9-syntax](https://github.com/lacygoill/vim9-syntax/tree/dfecb5bc0630f3c7e1cd70b4bb8fc68b4fbee50d) | 19 | dfecb5bc0630f3c7e1cd70b4bb8fc68b4fbee50d | 4 | 8714 | 9.2201 | 945 | 0 | 18 | 20 |
| [noscript/taberian.vim](https://github.com/noscript/taberian.vim/tree/d103bece9e70c581b28035a48703ab5a4b3bdbec) | 19 | d103bece9e70c581b28035a48703ab5a4b3bdbec | 2 | 466 | 1.4554 | 320 | 0 | 11 | 71 |
| [creativenull/vim-lspclient](https://github.com/creativenull/vim-lspclient/tree/be51e86240efd663295e55545a3d5b08af7d74d0) | 18 | be51e86240efd663295e55545a3d5b08af7d74d0 | 37 | 3023 | 6.2355 | 485 | 0 | 0 | 70 |
| [yegappan/fileselect](https://github.com/yegappan/fileselect/tree/d20310d043fd37e7eb1721953c9fec7cb11015f8) | 18 | d20310d043fd37e7eb1721953c9fec7cb11015f8 | 1 | 372 | 1.0024 | 371 | 0 | 0 | 2 |
| [habamax/vim-nod](https://github.com/habamax/vim-nod/tree/93279228bb5c10516887252142e7581db2103980) | 18 | 93279228bb5c10516887252142e7581db2103980 | 5 | 1570 | 10.2654 | 153 | 0 | 0 | 0 |
| [bfrg/vim-fzy](https://github.com/bfrg/vim-fzy/tree/ddce9886912780c3cba36b2fee25df08b98b34a3) | 17 | ddce9886912780c3cba36b2fee25df08b98b34a3 | 3 | 359 | 1.0450 | 344 | 0 | 0 | 0 |
| [greeschenko/vim9-ollama](https://github.com/greeschenko/vim9-ollama/tree/573c66b7288f4d1f993f6ef88a3703f2120487ed) | 15 | 573c66b7288f4d1f993f6ef88a3703f2120487ed | 2 | 417 | 0.5693 | 733 | 0 | 0 | 35 |
| [errael/splice9](https://github.com/errael/splice9/tree/b4d21d0577e12092fe15bcc509cf814f6f74fd06) | 15 | b4d21d0577e12092fe15bcc509cf814f6f74fd06 | 18 | 5602 | 11.5525 | 485 | 0 | 11 | 244 |
| [habamax/vim-ii](https://github.com/habamax/vim-ii/tree/0619ee7560088dc364a0b0cd1566b230c8893867) | 14 | 0619ee7560088dc364a0b0cd1566b230c8893867 | 5 | 385 | 0.6943 | 555 | 0 | 0 | 57 |
| [vim-jp/vim-vim9parser](https://github.com/vim-jp/vim-vim9parser/tree/9a302a5ee781eb915a1b54b3779b38437098724d) | 14 | 9a302a5ee781eb915a1b54b3779b38437098724d | 28 | 6905 | 14.3790 | 480 | 0 | 0 | 409 |
| [ubaldot/vim-highlight-yanked](https://github.com/ubaldot/vim-highlight-yanked/tree/0e0ad60977b9a948f0db2ac1488eee70d242b527) | 14 | 0e0ad60977b9a948f0db2ac1488eee70d242b527 | 1 | 99 | 0.1392 | 711 | 0 | 0 | 12 |
| [bfrg/vim-qf-history](https://github.com/bfrg/vim-qf-history/tree/742990e2cb8a68ddc47523ee6516475a6a55eedf) | 12 | 742990e2cb8a68ddc47523ee6516475a6a55eedf | 2 | 174 | 0.6058 | 287 | 0 | 0 | 1 |
| [wolandark/vim-ez-emoji](https://github.com/wolandark/vim-ez-emoji/tree/1f06c54f82aa51e18feb8a230aa78067938ef196) | 12 | 1f06c54f82aa51e18feb8a230aa78067938ef196 | 1 | 270 | 0.9975 | 271 | 0 | 18 | 20 |
| [yegappan/battleship](https://github.com/yegappan/battleship/tree/73ff195be451ee8a2613572bfb9104f25893f4f1) | 12 | 73ff195be451ee8a2613572bfb9104f25893f4f1 | 18 | 1807 | 4.3469 | 416 | 0 | 0 | 22 |
| [ShayHill/vim9-scratchterm](https://github.com/ShayHill/vim9-scratchterm/tree/e4231d56be6afe58d46cced304a102bc7e094309) | 12 | e4231d56be6afe58d46cced304a102bc7e094309 | 1 | 168 | 0.1991 | 844 | 0 | 0 | 5 |
| [gh-tui-tools/gh-review.vim](https://github.com/gh-tui-tools/gh-review.vim/tree/89fd3000df32cf7f1b95dc0dad12ac82bfa79325) | 12 | 89fd3000df32cf7f1b95dc0dad12ac82bfa79325 | 21 | 5484 | 17.5588 | 312 | 0 | 3 | 598 |
| [chrispane11/minifuzzy.vim](https://github.com/chrispane11/minifuzzy.vim/tree/df3ff7ce3e84497216d8c79847e2ea45ad96c6ba) | 12 | df3ff7ce3e84497216d8c79847e2ea45ad96c6ba | 4 | 347 | 1.2345 | 281 | 0 | 0 | 24 |
| [noscript/elevator.vim](https://github.com/noscript/elevator.vim/tree/03208e5f8813bcb2c7bf58f24668a16eff01eb2e) | 12 | 03208e5f8813bcb2c7bf58f24668a16eff01eb2e | 2 | 179 | 0.3797 | 471 | 0 | 2 | 20 |
| [ShayHill/vim9-focalpoint](https://github.com/ShayHill/vim9-focalpoint/tree/c614e77da7d9bb37b24348d5cc90f27f005e111c) | 11 | c614e77da7d9bb37b24348d5cc90f27f005e111c | 2 | 704 | 1.1292 | 623 | 0 | 1 | 60 |
| [girishji/ngram-complete.vim](https://github.com/girishji/ngram-complete.vim/tree/de89fc97f866bca277f8e5252d9c85f7ce95e600) | 11 | de89fc97f866bca277f8e5252d9c85f7ce95e600 | 4 | 219 | 0.5148 | 425 | 0 | 0 | 34 |
| [nda-cunh/SupraPacman](https://github.com/nda-cunh/SupraPacman/tree/7db21080367e7ba4ffb0a6eace0724bbc6f9a18f) | 11 | 7db21080367e7ba4ffb0a6eace0724bbc6f9a18f | 15 | 1737 | 6.1460 | 283 | 0 | 1 | 10 |
| Total |  |  | 387 | 93372 | 228.2562 | 409 | 11 | 154 | 6269 |
