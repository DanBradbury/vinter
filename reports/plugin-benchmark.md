# Vinter plugin benchmark

2026-12-02T05:59:47Z · Vinter 0.7.0 · Ruby 4.0.6 · arm64-darwin25

All 22 plugins had more than 10 GitHub stars at selection time. Vinter source revision: `c079052`.

Physical lines include comments and blanks in .vim files with a vim9script declaration on line 1. Single-process wall time includes file reads and linting. Discovery and line counting are excluded. Findings are Vinter diagnostics.

| Checkout | Stars | Revision | Files | LOC | Seconds | LOC/s | Errors | Warnings | All findings |
|---|---:|---|---:|---:|---:|---:|---:|---:|---:|
| [vim-fuzzbox/fuzzbox.vim](https://github.com/vim-fuzzbox/fuzzbox.vim/tree/d757bb71d33e9a754edc9588b315cee173584b07) | 167 | d757bb71d33e9a754edc9588b315cee173584b07 | 41 | 5932 | 13.2344 | 448 | 0 | 10 | 858 |
| [monkoose/vim9-stargate](https://github.com/monkoose/vim9-stargate/tree/b87f9e6f534de5cc261205f6fc7716ec1af28e3a) | 124 | b87f9e6f534de5cc261205f6fc7716ec1af28e3a | 6 | 877 | 1.6647 | 527 | 0 | 8 | 68 |
| [girishji/scope.vim](https://github.com/girishji/scope.vim/tree/40d5dd6b103a1405c562c2361b43f68cf326e4b6) | 89 | 40d5dd6b103a1405c562c2361b43f68cf326e4b6 | 6 | 1791 | 5.1177 | 350 | 2 | 1 | 178 |
| [habamax/vim-dir](https://github.com/habamax/vim-dir/tree/9f9aff84d664906f6224b80233910ec5bd498060) | 78 | 9f9aff84d664906f6224b80233910ec5bd498060 | 15 | 2643 | 6.8644 | 385 | 0 | 0 | 308 |
| [Eliot00/git-lens.vim](https://github.com/Eliot00/git-lens.vim/tree/6c22e05c3e43bbe6e2cdc02bbc2978886e50e27c) | 69 | 6c22e05c3e43bbe6e2cdc02bbc2978886e50e27c | 2 | 360 | 0.9943 | 362 | 0 | 0 | 19 |
| [bfrg/vim-qf-preview](https://github.com/bfrg/vim-qf-preview/tree/4e6a43ddbab7ebf3c586734727b1ef75155d4c3b) | 55 | 4e6a43ddbab7ebf3c586734727b1ef75155d4c3b | 2 | 289 | 1.1426 | 253 | 0 | 2 | 5 |
| [ubaldot/vim-replica](https://github.com/ubaldot/vim-replica/tree/22af3c7aea32c3fbc00a7a3835f5b959cd7239f8) | 31 | 22af3c7aea32c3fbc00a7a3835f5b959cd7239f8 | 13 | 2963 | 6.7021 | 442 | 3 | 9 | 132 |
| [habamax/vim-shout](https://github.com/habamax/vim-shout/tree/df63145b05c73e610739a2ebce4280a5389e7794) | 30 | df63145b05c73e610739a2ebce4280a5389e7794 | 4 | 424 | 0.6540 | 648 | 0 | 0 | 53 |
| [ycm/poplar.vim](https://github.com/ycm/poplar.vim/tree/9ad8dafed196030c9cca73fbeeefce3b927f8a77) | 23 | 9ad8dafed196030c9cca73fbeeefce3b927f8a77 | 7 | 1728 | 4.7178 | 366 | 0 | 0 | 46 |
| [girishji/vimbits](https://github.com/girishji/vimbits/tree/94576fb985dc6d2ceef228ce1c597fe50e5430e0) | 22 | 94576fb985dc6d2ceef228ce1c597fe50e5430e0 | 7 | 530 | 1.9347 | 274 | 1 | 0 | 80 |
| [lifepillar/vim-zeef](https://github.com/lifepillar/vim-zeef/tree/803b0ffa8e1541bc45a8ff70a9dda7b48ca5e6b7) | 22 | 803b0ffa8e1541bc45a8ff70a9dda7b48ca5e6b7 | 1 | 877 | 1.7750 | 494 | 1 | 23 | 123 |
| [girishji/easyjump.vim](https://github.com/girishji/easyjump.vim/tree/7be7e1b6e8000971d0f6ef9e8480f86094f56635) | 19 | 7be7e1b6e8000971d0f6ef9e8480f86094f56635 | 1 | 262 | 1.1269 | 233 | 0 | 0 | 46 |
| [creativenull/vim-lspclient](https://github.com/creativenull/vim-lspclient/tree/be51e86240efd663295e55545a3d5b08af7d74d0) | 18 | be51e86240efd663295e55545a3d5b08af7d74d0 | 37 | 3023 | 6.5084 | 464 | 0 | 0 | 70 |
| [bfrg/vim-fzy](https://github.com/bfrg/vim-fzy/tree/ddce9886912780c3cba36b2fee25df08b98b34a3) | 17 | ddce9886912780c3cba36b2fee25df08b98b34a3 | 3 | 359 | 1.0588 | 339 | 0 | 0 | 0 |
| [greeschenko/vim9-ollama](https://github.com/greeschenko/vim9-ollama/tree/573c66b7288f4d1f993f6ef88a3703f2120487ed) | 15 | 573c66b7288f4d1f993f6ef88a3703f2120487ed | 2 | 417 | 0.6031 | 691 | 0 | 0 | 35 |
| [errael/splice9](https://github.com/errael/splice9/tree/b4d21d0577e12092fe15bcc509cf814f6f74fd06) | 15 | b4d21d0577e12092fe15bcc509cf814f6f74fd06 | 18 | 5602 | 13.3144 | 421 | 0 | 10 | 237 |
| [habamax/vim-ii](https://github.com/habamax/vim-ii/tree/0619ee7560088dc364a0b0cd1566b230c8893867) | 14 | 0619ee7560088dc364a0b0cd1566b230c8893867 | 5 | 385 | 0.8053 | 478 | 6 | 29 | 89 |
| [vim-jp/vim-vim9parser](https://github.com/vim-jp/vim-vim9parser/tree/9a302a5ee781eb915a1b54b3779b38437098724d) | 14 | 9a302a5ee781eb915a1b54b3779b38437098724d | 28 | 6905 | 16.0460 | 430 | 27 | 0 | 436 |
| [bfrg/vim-qf-history](https://github.com/bfrg/vim-qf-history/tree/742990e2cb8a68ddc47523ee6516475a6a55eedf) | 12 | 742990e2cb8a68ddc47523ee6516475a6a55eedf | 2 | 174 | 0.6692 | 260 | 0 | 0 | 1 |
| [wolandark/vim-ez-emoji](https://github.com/wolandark/vim-ez-emoji/tree/1f06c54f82aa51e18feb8a230aa78067938ef196) | 12 | 1f06c54f82aa51e18feb8a230aa78067938ef196 | 1 | 270 | 1.1529 | 234 | 0 | 18 | 20 |
| [yegappan/battleship](https://github.com/yegappan/battleship/tree/73ff195be451ee8a2613572bfb9104f25893f4f1) | 12 | 73ff195be451ee8a2613572bfb9104f25893f4f1 | 18 | 1807 | 4.7648 | 379 | 7 | 2 | 31 |
| [ShayHill/vim9-focalpoint](https://github.com/ShayHill/vim9-focalpoint/tree/c614e77da7d9bb37b24348d5cc90f27f005e111c) | 11 | c614e77da7d9bb37b24348d5cc90f27f005e111c | 2 | 704 | 1.2618 | 558 | 2 | 1 | 62 |
| Total | | | 221 | 38322 | 92.1131 | 416 | 49 | 113 | 2897 |
