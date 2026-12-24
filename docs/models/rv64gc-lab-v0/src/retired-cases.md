# Cases retired from the tree

A superseded case credits nothing. The credit moved to its re-capture, no tool reads the old directory, and each one cost a pass of every doctrine that walks `evidence/`. So when the window that carries fetch faults closed, `P4-SYSTEM.14` a49-4 (2026-11-06) took 23 of them out of the tree, with the 16 overlay and effect files named for them: 3,700,566 B and 118,103 B. Two more had left at a49-1, when their guests changed in place. In version 1's window, `P4-SYSTEM.20` slice f1 (2026-11-14) took 40 more out, with the 40 configuration, effect and walk files named for them, 7,214,757 B and 193,715 B, in the commit that declared their successors. The other two, `rv64gc-m-forms-v7`, the review tools' default case, and `rv64gc-csr-set-v3`, whose trace the configuration-effect probe replayed, left at slice f3, once their successors were captured and credited, with the 3 files named for `rv64gc-csr-set-v3`. `P4-SYSTEM.23` slice b1 (2026-12-07) took `rv64gc-csr-set-v4` out, 266,403 B, with the 3 files named for it, 15,926 B, in the commit that declared `rv64gc-csr-set-v5` for the CSR set's pinned minimum of 38: contract version 5 supersedes the obligation it binds, so it could not stay. Its row reads back from `de59798e`, the last commit that tracked its whole capture before GEN-UNTRACK.3 e2 kept captures local; its case and outcome records stayed tracked, unchanged, until it left. Slice c (2026-12-08) took 40 more out, 7,686,576 B with the two legacy cases below, and the 40 configuration, effect and walk files named for them, 193,715 B, in the commit that declared their successors one id on; each reads back from `de59798e`, and a file still tracked from the commit before it. The M case's `rv64gc-m-forms-v8`, the review tools' captured default, left at slice e, once its successor was captured and credited.

Nothing was lost. Every byte stays in this repository's history, and `scripts/probe_div_capture_inputs.py` reads each row below back from it on every run: the directory's Git tree, which covers all 22 files (and the outcome record, where the tree held one), and the measured record's digest. The first 25 left once the new credits were current (`decision_superseded-cases-retired.md`). Since version 1's window a case leaves in the commit that declares its successor, and its history holds it just the same (`decision_a-predecessor-leaves-when-its-successor-is-declared.md`).

The other pages still name these cases where they say what was measured on them. Those are records of what ran; the commands on the pages that you can run today name cases that are in the tree.

## Read one back

The last commit in the table holds the directory:

```console
$ git ls-tree -r 178f9c6c:evidence/rv64gc-sstc-v1 | wc -l
      22
$ git rev-parse 178f9c6c:evidence/rv64gc-sstc-v1
7f9d44d1c946f8b171b8045078c2124684ef6fe8
$ git show 178f9c6c:evidence/rv64gc-sstc-v1/measured-experiment.sexp | shasum -a 256
801b9383ea21b40d582b662233dfc5f8abb3660aa1ed0e2db557261ec20a4396  -
```

## What stayed, until slice c

`rv64gc-signed-div-truncation-v2` and `rv64gc-m-forms-v3` credited nothing either, and they stayed while `scripts/matched_gpr_property.py` named them as `CASE_ID` and `M_FORMS_CASE_ID`, the tools' default case and fixture: that file is pinned by every case's manifest, so changing the two names would have lapsed every credit. The CSR set's window moved that file anyway, so its slice c (2026-12-08) moved both names to `rv64gc-m-forms-v9` and the two left, listed below with their successor in the requirement (`decision_legacy-cases-retire-with-the-next-recapture.md`).

## The cases

"Holds it now" is the case whose current credit answers the same requirement.

| Case | Requirement | Holds it now | Bytes | Last commit | Git tree | `measured-experiment.sexp` sha256 |
| --- | --- | --- | --- | --- | --- | --- |
| `rv64gc-alu-imm-v1` | `REQ-D-ALU-IMM` | `rv64gc-alu-imm-v5` | 107,997 | `8a40a249` | `98af6a7fabd3368862806da71a67c695d870e781` | `27bf858df65b21f4d50eb8b0392baba6b9d99774c9b7327c83d7006fb1e14680` |
| `rv64gc-alu-reg-v1` | `REQ-D-ALU-REG` | `rv64gc-alu-reg-v5` | 103,087 | `8a40a249` | `05a25554e843a040292945fe2ba5bdfe76d15295` | `41ec7ae6db63f83e1269e3803e4c2dcdc2f44c4b1ccf3ad2be348dc87bd094e1` |
| `rv64gc-counters-v1` | `REQ-GC-COUNTERS` | `rv64gc-counters-v5` | 148,286 | `3eb61efd` | `273df4791204506f773e1b97805a2a5f8d45abb2` | `76d4a37bb94ae910f6817a66ae73eca2951e48f98e7fed14a3dfeceee6e108b6` |
| `rv64gc-csr-access-v1` | `REQ-GC-CSR-ACCESS` | `rv64gc-csr-access-v5` | 150,661 | `3eb61efd` | `9d581186ba61a0574c7630f8c9b016e3e5d15b8e` | `b6f7c30b7275e3b0187707d4653f8a2e4c1f450ebf459649747dc5fb7ebc41ee` |
| `rv64gc-csr-set-v1` | `REQ-D-CSR-SET` | `rv64gc-csr-set-v6` | 260,121 | `a6f7d8fd` | `9fa7044bfac67429e7538691991524c253bbe47a` | `a0de4f8c848085eee2534fb7cdaf8a610420ed9866f0cbb7a9e470de38d84ce2` |
| `rv64gc-csr-set-v2` | `REQ-D-CSR-SET` | `rv64gc-csr-set-v6` | 260,135 | `178f9c6c` | `a7bc4ee33954305bf3d128603ad7dee5218841e2` | `d8f18593b02019d49be142daaaac1cfc295c21e5cb4e3256d5507adb98db3b19` |
| `rv64gc-ecall-ebreak-v1` | `REQ-D-ECALL-EBREAK` | `rv64gc-ecall-ebreak-v5` | 190,200 | `3eb61efd` | `d9d92be00c7805e185f36841b2cb6d9cb12efaf1` | `61742b70513c85f5cda60ef4cdb12227f24147649642ee579c439a560cbf68aa` |
| `rv64gc-fencei-v1` | `REQ-GC-FENCEI` | `rv64gc-fencei-v5` | 90,818 | `3eb61efd` | `1116a1ddcf8313933777d0de2a9e9a8bc92e0eac` | `9fc3b954fa305809fe4b65580f3d0d583fe025572b8710aaaf5bb8f9fb99481f` |
| `rv64gc-ialign-16-v1` | `REQ-D-IALIGN-16` | `rv64gc-ialign-16-v5` | 95,282 | `3eb61efd` | `14e0094f750456e5d3e286e2bbd8084daf13bfd9` | `bad8453d8c2f03806ab44d7d85e4cdf6b925eb597cde58e13da2577cccfed19b` |
| `rv64gc-jalr-lsb-v1` | `REQ-D-JALR-LSB` | `rv64gc-jalr-lsb-v5` | 103,443 | `8a40a249` | `30acd5a4ffe8178a240012e7924c5e4c6e30b7e1` | `04ff5c6f8e876365d04f9c7cdd213bec13d8b085b7f0c83941c23abdaf4816ed` |
| `rv64gc-load-ext-v1` | `REQ-D-LOAD-EXT` | `rv64gc-load-ext-v5` | 115,333 | `8a40a249` | `8e6070045a4ba3c2ce2984467806507decae9100` | `bc4b2d3b214f09316a136fbab9ddbd3036581b7326b25563d9c30b13bf0d20a7` |
| `rv64gc-load-x0-v1` | `REQ-D-LOAD-X0` | `rv64gc-load-x0-v5` | 151,917 | `8a40a249` | `5e83a5c14913aac70d3308ba8d5d6e8e5e997edc` | `d5fda2b4c63c5cbcafd88484256046f5b56ee982255961d77c1a1dd493798394` |
| `rv64gc-lui-auipc-v1` | `REQ-D-LUI-AUIPC` | `rv64gc-lui-auipc-v5` | 97,790 | `8a40a249` | `8654ea3ccb9c7941665601f7100fbb899cc77f4c` | `c9e17ce26016f2ffeb8d4a2270391e7d1fa95c0bfdcaa944014c93b966d4775c` |
| `rv64gc-m-forms-v4` | `REQ-GC-M` | `rv64gc-m-forms-v10` | 129,776 | `3c464095` | `8231ce5905fcf1bd4b4aff3cc0a805bb931c79d5` | `aadb5ef3360f1d14a79258522eea098802d492889a747d5be41eeed69e106e08` |
| `rv64gc-m-forms-v5` | `REQ-GC-M` | `rv64gc-m-forms-v10` | 129,869 | `2988d6a2` | `228a6a22686bac607f281e636ca3429341e33b82` | `1530832dd74c83297543d5fb5d1d150633cc3deeb46df7afcac11802ff657f8f` |
| `rv64gc-m-forms-v6` | `REQ-GC-M` | `rv64gc-m-forms-v10` | 129,886 | `178f9c6c` | `9f508dedd1edca08602e44b0d44553fcfa49523c` | `7998edb104616fff0980b41c3ec86eddd675a8ee8c782b6c682639e836497b4d` |
| `rv64gc-no-delay-slots-v1` | `REQ-D-NO-DELAY-SLOTS` | `rv64gc-no-delay-slots-v5` | 109,142 | `8a40a249` | `e96b3d5e83ec49507b079a21f4db07b2b5456007` | `e8d3d2756bba09c615fe016a1c61d3ffd710963f6e15b46112df99d497a0f44e` |
| `rv64gc-shamt-v1` | `REQ-D-SHAMT` | `rv64gc-shamt-v5` | 111,074 | `8a40a249` | `979c3232e724f9ae88b7f909debdf1160d3eb0c2` | `8fad52b38fce525ff8d0a9cce8461cc7cfe93310776f3c1ceb990be858a41120` |
| `rv64gc-sstc-v1` | `REQ-D-SSTC` | `rv64gc-sstc-v5` | 334,066 | `178f9c6c` | `7f9d44d1c946f8b171b8045078c2124684ef6fe8` | `801b9383ea21b40d582b662233dfc5f8abb3660aa1ed0e2db557261ec20a4396` |
| `rv64gc-wsuffix-v1` | `REQ-D-WSUFFIX` | `rv64gc-wsuffix-v5` | 106,748 | `8a40a249` | `a4aebb10f7e4d0237c2b034cd6272354dcd160a5` | `961ce2c73a953c70d1754176b51bf1ae6e0094075fabacef304fffeb53838503` |
| `rv64gc-xlen-forms-v1` | `REQ-D-XLEN` | `rv64gc-xlen-forms-v7` | 118,204 | `e32cc645` | `8687a2d15ac9786b1da07422f181d23a593455fa` | `d39825b0b4d7ccbada20d4d0545f26bb5fce1a79b5003b16dd99997cce041e41` |
| `rv64gc-xlen-forms-v2` | `REQ-D-XLEN` | `rv64gc-xlen-forms-v7` | 118,365 | `2988d6a2` | `95f6db518d74fde9f2089001aa744a499bc825e9` | `3e536d08b739ffd8a1ffd75d9dcf8ca438b4f7f77cb99475718cb41984f58fad` |
| `rv64gc-xlen-forms-v3` | `REQ-D-XLEN` | `rv64gc-xlen-forms-v7` | 118,925 | `178f9c6c` | `d616e5d1a54e414ccd14d761605fe76a0a5dd2d4` | `db2728201e01b4cccb0b51e37ec7f8f29f77d4af22513f16bd400846a520475f` |
| `rv64gc-zicntr-v1` | `REQ-D-ZICNTR` | `rv64gc-zicntr-v6` | 330,453 | `e5814f18` | `ede2ec8c87287540666d0468fe1f281ca8229418` | `723c296705e3aa140c3e4bf13cd22e30e85aa0deef741e3c8aaec7dd212c5b43` |
| `rv64gc-zicntr-v2` | `REQ-D-ZICNTR` | `rv64gc-zicntr-v6` | 330,467 | `178f9c6c` | `3558a240471e4ec8294fa19fb529fbe54986b03e` | `c2b55c2396067f9663ef61a4d9df029ae9261f0af57dbced2133937d5840620f` |
| `rv64gc-alu-imm-v2` | `REQ-D-ALU-IMM` | `rv64gc-alu-imm-v5` | 107,997 | `228c9d76` | `3ade7ba788431f10c8945d9bd74549db3f4485b4` | `d8159cefb9e8ddd209d8aa9205be6499a69b99c00ee9600b6547bf4bd91c7624` |
| `rv64gc-alu-reg-v2` | `REQ-D-ALU-REG` | `rv64gc-alu-reg-v5` | 103,087 | `228c9d76` | `7a3a08a41a1335563bf073009465e6f1c5c6bef8` | `fc17ca34d3ca147cff3bd1812f184b16a398555a02e244385a5e02086001f1de` |
| `rv64gc-c-forms-v1` | `REQ-GC-C` | `rv64gc-c-forms-v4` | 300,837 | `228c9d76` | `6af6d3bf1d64991e1f205176a25ce118553bad0f` | `a8795ba63d55ec942cb8786f99651b90bb09addc0a0633be6d8a16e20f6362c5` |
| `rv64gc-atomic-misalign-v1` | `REQ-D-ATOMIC-MISALIGN` | `rv64gc-atomic-misalign-v4` | 240,573 | `228c9d76` | `77fd9430fa5161a37fbe548ebb51ed58b9123caa` | `a78b331867bc0ca445acee6039303d7f2fe1eccf01f167a9fd44a29a8449c5e1` |
| `rv64gc-composition-v1` | `REQ-D-GC-COMPOSITION` | `rv64gc-composition-v4` | 120,409 | `228c9d76` | `a4fc7a5776d8ab44112597d49d3ff0aa1b5cecf1` | `d6a4446a9d07fc5933a2cc276973b6d89e56193370ae0b3e032c42773111395c` |
| `rv64gc-atomics-v1` | `REQ-GC-ATOMICS` | `rv64gc-atomics-v4` | 310,003 | `228c9d76` | `88b79e9ef90aa48281d8e219f75f26f5d703c6a9` | `a9c6a2f0256b40fa38c8c42661b7840cc0abc75b727d6469bbaa7331e24f2896` |
| `rv64gc-counters-v2` | `REQ-GC-COUNTERS` | `rv64gc-counters-v5` | 148,286 | `228c9d76` | `1da458a5aa00526526cb038c6bf4da68805b5e48` | `3aa72b511c401a619fb37085218c754629020a156b5e90fa459ecec9bec7e364` |
| `rv64gc-csr-access-v2` | `REQ-GC-CSR-ACCESS` | `rv64gc-csr-access-v5` | 165,757 | `228c9d76` | `9acf16c02df8ecf00f9968a20d9ec2a3ea842174` | `20f7d58dabe54d5636d6abbfeec581a6c0a2c50eb91b660232d81773383b2b9c` |
| `rv64gc-d-forms-v1` | `REQ-GC-D` | `rv64gc-d-forms-v4` | 401,449 | `228c9d76` | `269cfe9aa74a9e94ea66b941e27e741205fe4bd3` | `ab0630356bad8822b6d18a0bda62619680fff9091f32a6a1e1e9aeb7c57acb9b` |
| `rv64gc-ext-closure-v1` | `REQ-D-EXT-CLOSURE` | `rv64gc-ext-closure-v4` | 135,924 | `228c9d76` | `4b1830f86f5f84bd64af3022ba428fa29a1674de` | `c74bf7c641c3dffa13fb8070b06f3fdf5c8e97c92385bd53ff1e42666fd6cd82` |
| `rv64gc-ecall-ebreak-v2` | `REQ-D-ECALL-EBREAK` | `rv64gc-ecall-ebreak-v5` | 190,200 | `228c9d76` | `b5799578021e3da0cbc9f7dafddabeabc53080da` | `ed55336b939390102d1b8956e67f7b8a4cd3e56c924dbc1326e2096a735e0134` |
| `rv64gc-endian-v1` | `REQ-D-ENDIAN` | `rv64gc-endian-v4` | 118,060 | `228c9d76` | `d5ad1c55c3638291e6ad292b62a77ae61e903a1e` | `f1519eb530e37b0ebf23216ad579fcf2fa894b9f52c17af7a90e6e74c9b22bbb` |
| `rv64gc-f-forms-v1` | `REQ-GC-F` | `rv64gc-f-forms-v4` | 389,704 | `228c9d76` | `71b1114e8bff4a0c8c6d52d329350e70bdc5d085` | `098f2565f8045da5eaf1f5f75b6a2fd2b942c275175cabfa7fdf378894da9f99` |
| `rv64gc-fencei-v2` | `REQ-GC-FENCEI` | `rv64gc-fencei-v5` | 99,195 | `228c9d76` | `a8015efa3e4fbe4209af99129fa0fda905bb2ffe` | `bf596e7c7944ed142d09c4201b0e60622f920a2f82befacecc1b676c37bbf963` |
| `rv64gc-fence-v1` | `REQ-D-FENCE` | `rv64gc-fence-v4` | 119,327 | `228c9d76` | `10cd23a3ef20053c93aaffc9641f17a5e6e3359f` | `ba631299a09d72809a3f04ceea00aac23b159f42b298b1f41603b93639fb9ef9` |
| `rv64gc-fault-priority-v1` | `REQ-D-FAULT-PRIORITY` | `rv64gc-fault-priority-v4` | 316,861 | `228c9d76` | `7ae3c9f208204f9d69295c60271ee30ddee75ee2` | `884f71918f6fecca4042341d0973668244b0b3ee4990f89847769520f62cc440` |
| `rv64gc-ialign-16-v2` | `REQ-D-IALIGN-16` | `rv64gc-ialign-16-v5` | 95,393 | `228c9d76` | `cc169675ea3f47b97bd1ac35af4d67860ab14d12` | `3a6a0f30be5173c6f7b9b99c59d7f843098bb25264e5404f654edbc86a29d387` |
| `rv64gc-load-x0-v2` | `REQ-D-LOAD-X0` | `rv64gc-load-x0-v5` | 151,917 | `228c9d76` | `79d2de03d2f43bad6f273aded54caa2d76e56a1a` | `de9b732a58b0f1f69690fa4ee6b892796db1fb881d1845dcf29408622d4f184b` |
| `rv64gc-load-ext-v2` | `REQ-D-LOAD-EXT` | `rv64gc-load-ext-v5` | 115,333 | `228c9d76` | `f87f7a8c97b0aa2f2422e5114eab4048085d1ca7` | `c93bdd565a20a629e7e311b2a083833a2973b7ddcfb371904ee50d9fda6c80ba` |
| `rv64gc-jalr-lsb-v2` | `REQ-D-JALR-LSB` | `rv64gc-jalr-lsb-v5` | 103,443 | `228c9d76` | `b33e083c220289143ebc63a4e3058c00f2ea22a9` | `c4856561e770ab01887f80e227d08fb3158c2e790782c6747e5cc57a5680dbc0` |
| `rv64gc-lui-auipc-v2` | `REQ-D-LUI-AUIPC` | `rv64gc-lui-auipc-v5` | 97,790 | `228c9d76` | `782e4b7ec1ffab2a65a29b6abd801f69fbb13c92` | `3bd11dba2f5b9e7bad63cc4e30af7bba7a8751c5b83ee138aa35679a9f17e520` |
| `rv64gc-no-delay-slots-v2` | `REQ-D-NO-DELAY-SLOTS` | `rv64gc-no-delay-slots-v5` | 109,142 | `228c9d76` | `bae6001296f9911e2087b66debfa4244253fa3a9` | `6c12cb8b6adff8049d57518bd08eac50bf79d680ff9257d40acc60ade530397e` |
| `rv64gc-no-h-v1` | `REQ-D-NO-H` | `rv64gc-no-h-v4` | 100,119 | `228c9d76` | `7143bab1f8f172f088a7342b288843e67c16c186` | `0f6a17552aedb68de0aeb09af4d2f8d11d8815e0baa0da08957678738e00c158` |
| `rv64gc-partial-progress-v1` | `REQ-GC-PARTIAL-PROGRESS` | `rv64gc-partial-progress-v4` | 220,174 | `228c9d76` | `7e9d4982b79425d08a82f7b68352e57d0ed7e76a` | `e6ae0e6a333fc3f6566aa759d9c86121a9c5a231ed5d4a8b08df17e6c0e9e09d` |
| `rv64gc-priv-forms-v1` | `REQ-GC-PRIV-INSNS` | `rv64gc-priv-forms-v4` | 347,089 | `228c9d76` | `07506db43d6029e44ec429d5749fa03fbb57ac6c` | `79e752e4f8976dd39bf5bacc92012e85b783bbfde3c8aedfe297d6c2055193f5` |
| `rv64gc-no-pmp-v1` | `REQ-D-NO-PMP` | `rv64gc-no-pmp-v4` | 113,145 | `228c9d76` | `8efd761f70818eea500c74f04bbc96381edc317a` | `8e6da2e5d1cf7f598704b0c019cb48b57d9812e4f114ec5b11bf03270c334f5e` |
| `rv64gc-priv-insns-v1` | `REQ-D-PRIV-INSNS` | `rv64gc-priv-insns-v4` | 104,564 | `228c9d76` | `cd6a6676d2dfc8526dfb160079ad7dac05044644` | `5aaf71559610c6d61b04a883d969a51b29fb44ffd943aed0e7fd31dd043c2192` |
| `rv64gc-reservation-v1` | `REQ-D-RESERVATION` | `rv64gc-reservation-v4` | 235,568 | `228c9d76` | `7d4e9eb4c4d9a4632a5fba91195f2156d8447de4` | `9704f8d4b35857ea7006fcb0f863ca055f18cb12b67f9c4e997776e36d3da5b3` |
| `rv64gc-priv-revision-v1` | `REQ-D-PRIV-REVISION` | `rv64gc-priv-revision-v4` | 111,537 | `228c9d76` | `2702b3cf52b2e263eb7db4a2b7f1605f8e48a9d2` | `224522d8f20effca248ba8233c1060589241977f5ec9b641fbb8a87783776ea2` |
| `rv64gc-priv-modes-v1` | `REQ-D-PRIV-MODES` | `rv64gc-priv-modes-v4` | 173,693 | `228c9d76` | `3f4082d3464d6c8d7381a49dd53be5157b496633` | `c25f84eab25b567be5174fe56ea5b7ae857fcc9f5d6600a307a7d84a6594159a` |
| `rv64gc-rvwmo-v1` | `REQ-D-RVWMO` | `rv64gc-rvwmo-v4` | 113,333 | `228c9d76` | `ef21a0206d002e5ef01442bd1a0cc3d0f234fa51` | `889d11ea2aa3912049e976970792410f68f0b8e9f98c0c9ecbcf9e6c26ad33e4` |
| `rv64gc-shamt-v2` | `REQ-D-SHAMT` | `rv64gc-shamt-v5` | 111,074 | `228c9d76` | `40e056c478b56d752f6a34f93aa6a32b611060ac` | `84c147cd2a7aeac6cfcba8fb99530ecdfa0fd8a00afe03bfa1fab855136e26e8` |
| `rv64gc-sc-deterministic-v1` | `REQ-D-SC-DETERMINISTIC` | `rv64gc-sc-deterministic-v4` | 214,599 | `228c9d76` | `b7d63c75353ec7f5f9ae298a83dfe6a4cc1a17d2` | `d956f455bbaff00e22184e4c1fc884f5f7dbcf5915b3fcfad1fdc63f2ce224dd` |
| `rv64gc-walk-implicit-v1` | `REQ-D-WALK-IMPLICIT` | `rv64gc-walk-implicit-v4` | 155,701 | `228c9d76` | `7cd66c1044d44dd3c3286b395e3a35b1fe6e66c4` | `a1652370c5748e2bbafe5d797d380d1c1b24cfe71011a20a599f5cfa6978ce7f` |
| `rv64gc-svade-v1` | `REQ-D-SVADE` | `rv64gc-svade-v4` | 193,146 | `228c9d76` | `99011bb2a0ebff3cafaa194923e94acd63863f93` | `d0ad7094446b2caaf54b471d5ce55aaf115c2a9bc59349e5e91bc622c41e8116` |
| `rv64gc-sv39-v1` | `REQ-D-SV39` | `rv64gc-sv39-v4` | 190,113 | `228c9d76` | `b4a7bbba5971abaec9d0621ea2653d50cf5f4cf2` | `62ea14c63686b70c5761ba046967ecca485b70eafb8ed3bb0994014828ed79f7` |
| `rv64gc-sstc-v2` | `REQ-D-SSTC` | `rv64gc-sstc-v5` | 334,069 | `228c9d76` | `7757da93bfe32846b7079cae1b039507f01e1f7d` | `0c84e833b2862001263d74210105dabb36219483f5d6e7bf65fb69477a2ed1a8` |
| `rv64gc-zicntr-v3` | `REQ-D-ZICNTR` | `rv64gc-zicntr-v6` | 330,470 | `228c9d76` | `83c77ffae845b3cd3d7471d7ea6a6257103c64f4` | `88b6adfb8b78c0bbba0ffafc8709784242fd24415bb36e411434733501f90a6a` |
| `rv64gc-xlen-forms-v4` | `REQ-D-XLEN` | `rv64gc-xlen-forms-v7` | 118,928 | `228c9d76` | `f68afa630d2b708ff930a58eb28c33871ac99f5f` | `0b87cbce6ce388e25523a05262ab432d77625a3242c201b51a72504a98cd5342` |
| `rv64gc-wsuffix-v2` | `REQ-D-WSUFFIX` | `rv64gc-wsuffix-v5` | 106,748 | `228c9d76` | `8c4a44659bf9ebda2351736e1a74c6423de0f253` | `e036103d04a959701f571058d2a566da09db0123d75218cdf34cd8eb488a9475` |
| `rv64gc-m-forms-v7` | `REQ-GC-M` | `rv64gc-m-forms-v10` | 129,889 | `5c3d6737` | `36eca3957a60d1d05d983c8e6e5ad920c538c47d` | `7527a85c33acaae90d929a70f008adaa892dd3af7a67664d1db51e275176748e` |
| `rv64gc-csr-set-v3` | `REQ-D-CSR-SET` | `rv64gc-csr-set-v6` | 260,138 | `5c3d6737` | `690219451bc0b241569ba59e3a6f10d0788e06d6` | `bf24e2583a868fc5d1f90aabf3989830afeaf4c1b9e3c6c314ef35905d2d5cde` |
| `rv64gc-csr-set-v4` | `REQ-D-CSR-SET` | `rv64gc-csr-set-v6` | 266,403 | `de59798e` | `1142f5b40837bf166f1377d3b36829d957a682f3` | `dc628b5fa0c8db6a7833c6cf39fba1f1b6633f01c5554b3c3129251a5541d71d` |
| `rv64gc-alu-imm-v3` | `REQ-D-ALU-IMM` | `rv64gc-alu-imm-v5` | 113,540 | `de59798e` | `410a9ff2a1f345bd96ce40f2830bc6b5a6de95b8` | `559028769f6499a6d519791f7857042962f05ae33036be11966064d828185298` |
| `rv64gc-alu-reg-v3` | `REQ-D-ALU-REG` | `rv64gc-alu-reg-v5` | 108,630 | `de59798e` | `c1ea5f722622a7b12e2413f9d03ce30b9ea0f852` | `2f301777c0ce27a5d565a7f38213d0bc625cfdeb219b0aeece9cc3b5f3d12f9f` |
| `rv64gc-atomic-misalign-v2` | `REQ-D-ATOMIC-MISALIGN` | `rv64gc-atomic-misalign-v4` | 247,033 | `de59798e` | `8efee8e6ae65fb44db90bd2aa1bc7057aba5d5f8` | `e4c36de6c95e6a4dcc785afb47a3f2d2da7f0250015e7699a2f203f9323dbc90` |
| `rv64gc-atomics-v2` | `REQ-GC-ATOMICS` | `rv64gc-atomics-v4` | 315,554 | `de59798e` | `32b643e52cacb3216c2818ae1a8c2cd76977f7e8` | `92cef4788bf48939b3e86f924d338750f043ccf7ccc28e86371d07cecc51cec5` |
| `rv64gc-c-forms-v2` | `REQ-GC-C` | `rv64gc-c-forms-v4` | 306,388 | `de59798e` | `fd31e895cd4bf006a66adfa984786bb86e8e83a9` | `76f8ecf4ff10c60007f4e7a153fabecfc5d958969a96a58d344a03b8b7061392` |
| `rv64gc-composition-v2` | `REQ-D-GC-COMPOSITION` | `rv64gc-composition-v4` | 126,064 | `de59798e` | `8d5c8706ce08a23517e299b7e2fed9dfb0739935` | `233bc67654d05ef146e9e89a5642bffda939097878d141876783919852c526db` |
| `rv64gc-counters-v3` | `REQ-GC-COUNTERS` | `rv64gc-counters-v5` | 153,859 | `de59798e` | `002c3828af237c29e0e935f229455b24c157052f` | `7c6e1a082c93049d7908b3f05275da10ffb063b8b2be7d6bec49bd9c7e468707` |
| `rv64gc-csr-access-v3` | `REQ-GC-CSR-ACCESS` | `rv64gc-csr-access-v5` | 171,386 | `de59798e` | `c92bbf9b7b146e5dd934766c62120b6e0a77dbf0` | `7c1b02bf39e24647ead6029bb4e8567349c0165e157dbd2eaf05129b3aed03a1` |
| `rv64gc-d-forms-v2` | `REQ-GC-D` | `rv64gc-d-forms-v4` | 407,000 | `de59798e` | `9e84c69faffa230e0f54c9b7c62500bcdfc41e0d` | `9f880c547427746e7fe564ea4427e96471a791bae28bec9b1d20e9f67087b8f8` |
| `rv64gc-ecall-ebreak-v3` | `REQ-D-ECALL-EBREAK` | `rv64gc-ecall-ebreak-v5` | 195,888 | `de59798e` | `3ad8cb8da03679aed6b850d4c033ab3452a1781f` | `22c4e1d94aa3212e61818636a4f2a1b5a27fa8042e915f64f1bad459aa810b16` |
| `rv64gc-endian-v2` | `REQ-D-ENDIAN` | `rv64gc-endian-v4` | 123,575 | `de59798e` | `7fe92d089643c32a1fb64ce4702c9b5dc1726868` | `51303f300c828641c98141034ad988f1ee733bb36ec1f8d7cfb8ea204abd266b` |
| `rv64gc-ext-closure-v2` | `REQ-D-EXT-CLOSURE` | `rv64gc-ext-closure-v4` | 141,581 | `de59798e` | `30d8bee00eb2c0738f6916491ecff3e10ce1075d` | `9f71e6d66da8a42bedeadc45c402bc77ebe89a028baca4b136ed18b28c943581` |
| `rv64gc-f-forms-v2` | `REQ-GC-F` | `rv64gc-f-forms-v4` | 395,255 | `de59798e` | `88123064e4aa9f278f22595e5f92cd9d0983d669` | `1c87177f6a0697b4193aab5e04b007113bad87757c882fd578dc996d7ec8bdd0` |
| `rv64gc-fault-priority-v2` | `REQ-D-FAULT-PRIORITY` | `rv64gc-fault-priority-v4` | 323,293 | `de59798e` | `49ff11d3158e70275784247d447684efcecbbe5c` | `aecae108408040ed3195d4d750b580d510153de4c8d607c3ca99377636e5e4de` |
| `rv64gc-fence-v2` | `REQ-D-FENCE` | `rv64gc-fence-v4` | 124,814 | `de59798e` | `066d17b34e78b4ff7e641fcac2ec55db0c8ace61` | `c939dd61df925be149005aaef221d56f6367c2e7e219ebf4a9e76a4266ac9f44` |
| `rv64gc-fencei-v3` | `REQ-GC-FENCEI` | `rv64gc-fencei-v5` | 104,710 | `de59798e` | `34df6d3df7225e37f44664ad5a302baf79c09f7a` | `cbbd3362fa2fbd390e27839024efc24b3fe4ed178f8577ccfde759394f8b99da` |
| `rv64gc-ialign-16-v3` | `REQ-D-IALIGN-16` | `rv64gc-ialign-16-v5` | 100,991 | `de59798e` | `d9759b943a80357dd4c7f193f89fe8fd106aed13` | `bd76325485f7e8e01c61cacb44ff92d86a970140e74b4dac313b8a0a78ad0d37` |
| `rv64gc-jalr-lsb-v3` | `REQ-D-JALR-LSB` | `rv64gc-jalr-lsb-v5` | 109,014 | `de59798e` | `88bcecf8b68a586ca9fb2c81a1134ced0e412bd8` | `148d046cf5169146c3295c53bb10d1665b2bfb34607d74cf218e142ff4c5decb` |
| `rv64gc-load-ext-v3` | `REQ-D-LOAD-EXT` | `rv64gc-load-ext-v5` | 120,904 | `de59798e` | `b56ddd809c30500551f41f922eadb12479ea8256` | `ffe3412c681ee2f9254ce25955300877ba2ebb7b38a5a0d0a6143102027091ac` |
| `rv64gc-load-x0-v3` | `REQ-D-LOAD-X0` | `rv64gc-load-x0-v5` | 157,462 | `de59798e` | `6cba60feaa1d348199b5d5229335873a42edd6bb` | `8b822ef6d4af41c53708c0557c7f50de6741ccd0f8afcb4b6f7ddaf96a48867f` |
| `rv64gc-lui-auipc-v3` | `REQ-D-LUI-AUIPC` | `rv64gc-lui-auipc-v5` | 103,388 | `de59798e` | `6632efd9825bded2a562579ffac82e00b1aa2456` | `fa260ba372179bd1d9cf0c6b8c934b07eef445eba163bd1953be64d960a7800f` |
| `rv64gc-no-delay-slots-v3` | `REQ-D-NO-DELAY-SLOTS` | `rv64gc-no-delay-slots-v5` | 114,881 | `de59798e` | `2b0eb0d79c21df8a1d629b841249226b825af7ab` | `78d9bad17dbe2c1002c2c051d463601fcbe1f2d699d921a946e89b8c0be8b597` |
| `rv64gc-no-h-v2` | `REQ-D-NO-H` | `rv64gc-no-h-v4` | 106,321 | `de59798e` | `5431774e77ceeb1eba087dffd102a906de1af934` | `7202b4c37608c2cbcf5e1af7e39bfd78c45c9daecffdbac47953ea75a321af75` |
| `rv64gc-no-pmp-v2` | `REQ-D-NO-PMP` | `rv64gc-no-pmp-v4` | 119,363 | `de59798e` | `ae470eebd08d766e9e54dc4b0a5f46f5ce24cfdd` | `8dd1e14aaddeeba54094865364c95ac0e5f709e92b701907f13fdab0e0becc7e` |
| `rv64gc-partial-progress-v2` | `REQ-GC-PARTIAL-PROGRESS` | `rv64gc-partial-progress-v4` | 225,974 | `de59798e` | `6b3032181530817c85efa8b2239dcdb57fb6c512` | `5feed26872e23f5c0ca61f9581eb8c27ce5b586fa67c414bd8315307f90f352c` |
| `rv64gc-priv-forms-v2` | `REQ-GC-PRIV-INSNS` | `rv64gc-priv-forms-v4` | 352,721 | `de59798e` | `e79f1ac7828450858ffb202cd20a631af4fec644` | `608138ee4f98bbddc81c74cb93482df6d85940b897f0bc3103ca595e417a85f0` |
| `rv64gc-priv-insns-v2` | `REQ-D-PRIV-INSNS` | `rv64gc-priv-insns-v4` | 110,194 | `de59798e` | `4cef615d6f2c23a25ccecba9701385037eb02e2c` | `bc087b47c470b7fde6d036c35a227e7702646e5c97007a2e1b07aa115377a1ed` |
| `rv64gc-priv-modes-v2` | `REQ-D-PRIV-MODES` | `rv64gc-priv-modes-v4` | 180,083 | `de59798e` | `2eb57d5874d5e0359dd4d58120e912d1a876a1c9` | `15124b424ed49fdacfc748629e7665ca7ba0a90fb608a99f9a7f71fcd52816ef` |
| `rv64gc-priv-revision-v2` | `REQ-D-PRIV-REVISION` | `rv64gc-priv-revision-v4` | 117,251 | `de59798e` | `b6edfdce8db2902472160367b4a8428a125e024c` | `5f570088a6c09d9eded006cff9a0367dfa4d666753ad4ee5ef4d1abcc670c6af` |
| `rv64gc-reservation-v2` | `REQ-D-RESERVATION` | `rv64gc-reservation-v4` | 241,961 | `de59798e` | `974ea00b67a3a9faade6b13fb44ebe3f201029bc` | `c9dbddc6124655f8927e02401cc3566b190be2c3c282a273217986ed26a0231a` |
| `rv64gc-rvwmo-v2` | `REQ-D-RVWMO` | `rv64gc-rvwmo-v4` | 118,823 | `de59798e` | `cc773f7e0812262b6092722bdb436d773945b244` | `378f005f10b3827eb3128412bf121146d7d818199ff822408422f4f3b5618b7b` |
| `rv64gc-sc-deterministic-v2` | `REQ-D-SC-DETERMINISTIC` | `rv64gc-sc-deterministic-v4` | 221,147 | `de59798e` | `50c88895d20571561c17967a45e53ed86603e3b2` | `d6c766154741e1d3e8554cd6fe97a41266592febd38f39b540bc50a069cb04ad` |
| `rv64gc-shamt-v3` | `REQ-D-SHAMT` | `rv64gc-shamt-v5` | 116,561 | `de59798e` | `68fffeb1d1f07bf8a5fe542887d5f2d0ac859818` | `709d9237e30e61c6e94cbb711917c83a9c201db31ea3d9c9512ccea0aa0d05cd` |
| `rv64gc-sstc-v3` | `REQ-D-SSTC` | `rv64gc-sstc-v5` | 340,228 | `de59798e` | `81aed7133464ba0fabd320a007be136514ed2a90` | `612ffa26942c1748a95b56d18b2e28db9bc98a93fea9300b3d51e133ccecd985` |
| `rv64gc-sv39-v2` | `REQ-D-SV39` | `rv64gc-sv39-v4` | 196,306 | `de59798e` | `371beda9f8dec085fb1e2cb0553ac7be3c042ac7` | `3c5af9c7342009982281ba14d390d869d0958f3d4d234c4bbb8a01e9519deec5` |
| `rv64gc-svade-v2` | `REQ-D-SVADE` | `rv64gc-svade-v4` | 199,349 | `de59798e` | `33904eeda84ea643378c2c8de5c19a6fbb409dcd` | `f91c76535ab8c4b8e0549ca629a2ef3821f3472f503b6ffdf8bdd90dfc23fbe5` |
| `rv64gc-walk-implicit-v2` | `REQ-D-WALK-IMPLICIT` | `rv64gc-walk-implicit-v4` | 162,445 | `de59798e` | `d1e331127129064e5b7e9628b94a2956ac22bd12` | `329500f52b140f48f1fb325c5d7e237ad915714e01cc65050bc85c9ea66f80ca` |
| `rv64gc-wsuffix-v3` | `REQ-D-WSUFFIX` | `rv64gc-wsuffix-v5` | 112,291 | `de59798e` | `c158c3195887dcf61de7b115412957c3fb4cb76d` | `ccaec0dd2a27ed8226eb0cafa5468d3d82f4c933e55f9d8fcecbdba63094ef5a` |
| `rv64gc-xlen-forms-v5` | `REQ-D-XLEN` | `rv64gc-xlen-forms-v7` | 124,555 | `de59798e` | `1ae3ed4227bd7f705d6923d871b8d064e9b5251e` | `440c4d698f53597e2ca5220254841043767a497a2a5a6747ce21c10bc017dac9` |
| `rv64gc-zicntr-v4` | `REQ-D-ZICNTR` | `rv64gc-zicntr-v6` | 336,689 | `de59798e` | `22d3ea00afa4ceac207b33c61ddd7c03f8c35ec1` | `b9cc6cfed9391c71bdb5939a18f7482eef90a789cc7493abbd9ee454e28bfe55` |
| `rv64gc-m-forms-v3` | `REQ-GC-M` | `rv64gc-m-forms-v10` | 133,849 | `de59798e` | `0d0f027d1fe752a6ef08ffd80b5bc779f1edfb89` | `fb22d5e5554a0e132c231e5551ed8314ab4be35ff93e7f086fceeacb6235a152` |
| `rv64gc-signed-div-truncation-v2` | `REQ-GC-M` | `rv64gc-m-forms-v10` | 105,255 | `de59798e` | `25dc5bc524449b25a3121c4952836161359d1d76` | `2cb6c7041be5a6e52213c57fe7b1507ad096e76aebcc8323884679526fc6b29e` |
| `rv64gc-m-forms-v8` | `REQ-GC-M` | `rv64gc-m-forms-v10` | 135,432 | `de59798e` | `4838d88deffe7379132a1e5489887a05a4503982` | `beb996a107d1181011dd34676403da0c299d3280529394cc499a2fb4c452f4ae` |

## Their configurations and effects

These sat beside the profile override, named for their cases. The re-captures carry their own. Each of the first 16 effects was byte-identical to its predecessor's; version 1's window measured its 12 effects and its walk again at slice f2, each byte-identical to its predecessor's.

| Path | Bytes | Last commit | sha256 |
| --- | --- | --- | --- |
| `profiles/rv64gc-lab-v0/reference/rv64gc-counters-v1.overlay.sexp` | 602 | `507c3017` | `7d2409195650894956d90725be3bb1deb5a7084d69a69ea500c7cf8ba256bb8e` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-csr-set-v1.effect.sexp` | 762 | `a6f7d8fd` | `1545a8d5066c872536185e4a2f6b3115d7397225eca83c7365b0cc44850e902c` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-csr-set-v1.effect.trace` | 14,236 | `a6f7d8fd` | `2a82805291293290c84cdd0e70ed95e0a29e7596610c0f6d5928849902dcb798` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-csr-set-v1.overlay.sexp` | 928 | `b95a8f66` | `99f851c6ff1c716f60271346f71dcd186fd36a493a97a52981982e45d2b7a2f0` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-csr-set-v2.effect.sexp` | 762 | `178f9c6c` | `426315bdc35f39dcd096e033ce6228625ecd54b0b49dae47254e4465668b8769` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-csr-set-v2.effect.trace` | 14,236 | `178f9c6c` | `2a82805291293290c84cdd0e70ed95e0a29e7596610c0f6d5928849902dcb798` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-csr-set-v2.overlay.sexp` | 928 | `18a09566` | `208fe4ccdb18d442e2332e239c863847ba395d652e0db641d83a7d4c4cc22f6a` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-sstc-v1.effect.sexp` | 756 | `178f9c6c` | `a81f3c2fb40b97e7526b80d206612a98519bb1ac20690578cf248f365b6bf386` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-sstc-v1.effect.trace` | 25,773 | `178f9c6c` | `2b6738588b6160695e1f3296e0f19fb17c3bc3851d52689404b02e4048806f33` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-sstc-v1.overlay.sexp` | 794 | `18a09566` | `cd2a2b01a9bb07da645a4e60c1ed001f90753f89694b63ebec49936dcb032a06` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-zicntr-v1.effect.sexp` | 760 | `e5814f18` | `e5318a0ff1fc2e7d237a4e4b59701b819e23b7b9d3ba30f04914b4c2b00e42cd` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-zicntr-v1.effect.trace` | 27,617 | `e5814f18` | `896814f3f54e1a2bf9af3de7a61e4dac6f831921e7e946c67c28c39362913570` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-zicntr-v1.overlay.sexp` | 786 | `cab19894` | `6836d32f1915cccb1e1277ef9196f84149c68aff07c6faa732f2a28318ac1155` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-zicntr-v2.effect.sexp` | 760 | `178f9c6c` | `6a03a2e8f16902d4163f5d30ebb9b19cda47910ec2530e98ab5421b0b5e11759` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-zicntr-v2.effect.trace` | 27,617 | `178f9c6c` | `896814f3f54e1a2bf9af3de7a61e4dac6f831921e7e946c67c28c39362913570` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-zicntr-v2.overlay.sexp` | 786 | `18a09566` | `80133c4fbecbc07c7f7e7ec455840a2323fb6b7bac526f587c44530b37d4e26d` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-atomic-misalign-v1.alternative.sexp` | 477 | `228c9d76` | `7f522ba7573cad18fce652d2593cd11958f3259d716494c40a750ada7aaa13ea` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-atomic-misalign-v1.effect.sexp` | 778 | `228c9d76` | `d2182596f148c7b86453d89165cb915b181228d7fc4e9e34ecbd31148e8d7944` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-atomic-misalign-v1.effect.trace` | 16,635 | `228c9d76` | `85b509da3bc0c171a208755c36c27e65785dec2d29cecb0ef311792475c6bee5` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-composition-v1.overlay.sexp` | 574 | `228c9d76` | `bb4576940e8134eccc53bf9c284f8b639ed5fa5b0de41f4ded34e26fe70f314f` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-counters-v2.overlay.sexp` | 602 | `228c9d76` | `a522f5f26e3788d20fb2104ca3f4888dd017a7a64392d5f3c787bb1ad546b96e` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-fault-priority-v1.alternative.sexp` | 420 | `228c9d76` | `88fbcb6ecfb08eaeb89fa627927cd973e5ddaf9b5e7338527e86232693bc9581` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-fault-priority-v1.effect.sexp` | 776 | `228c9d76` | `f87b1be56d1a9ffe27c6dbb573234c24705508706fd29397c3d986ca5463b5ea` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-fault-priority-v1.effect.trace` | 24,896 | `228c9d76` | `143925c3dded74208406f106a7b11489e6d1c09bf7666c1ab1d0289ef76980b8` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-no-h-v1.alternative.sexp` | 424 | `228c9d76` | `77e0625ce91186c871fcfbf4365718afe9819b8f248f19a7f0f980f55aee8d3b` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-no-h-v1.effect.sexp` | 754 | `228c9d76` | `b2da41a6b7245f0ee172e566c55bed132e63fb6a92692d45235389236d3d806f` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-no-h-v1.effect.trace` | 1,631 | `228c9d76` | `da7e2d3ec2310825c7415db8432a330855b2dd9b08c8a561c0d807ad72837abb` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-priv-forms-v1.overlay.sexp` | 448 | `228c9d76` | `d6a2ff66acbac4d8ca326109fd3b2c35e8d24643dc9e472049d6d676e138425e` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-no-pmp-v1.alternative.sexp` | 497 | `228c9d76` | `fb72c3e1d296a982a6b9b9f730213551bd9157281ae9018a6a2815154d2451fe` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-no-pmp-v1.effect.sexp` | 758 | `228c9d76` | `26c79b889177319b05a97381d6af5b743509bf189a5a8d420558324175295369` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-no-pmp-v1.effect.trace` | 3,433 | `228c9d76` | `81f8cc9309da7f2057b1f83d4e57665682eaee50d2df88375610ee307ceb9bc4` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-priv-insns-v1.overlay.sexp` | 413 | `228c9d76` | `d736c3fd2166954e5fe6c6ff93912acc669bdf14f233097946af2ab9a04eb5e0` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-reservation-v1.effect.sexp` | 770 | `228c9d76` | `81ceb99d557b21a4c5979032a2237126f18d99b58068e82ed265b4eff1e8d118` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-reservation-v1.effect.trace` | 15,676 | `228c9d76` | `2cd31190af0b199ea576e6d0f4f998c1904b8b0ca0adf72e2edc229d79a640d3` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-reservation-v1.overlay.sexp` | 470 | `228c9d76` | `e989d0e4d2c45796961b53c26b5575e12507e54b76be51f143796742ae2d609b` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-priv-modes-v1.alternative.sexp` | 510 | `228c9d76` | `05ed8480b198528f60ec9433702efceb5eac0380c3d05c761dbbf9316b91c3a8` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-priv-modes-v1.effect.sexp` | 767 | `228c9d76` | `f05197ea07f1e023afb2e10b7e91a1a66a62cf2c5e9365d1c3ec5e37215428a2` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-priv-modes-v1.effect.trace` | 9,448 | `228c9d76` | `7fb9123be3e36d04fbba596322fe49f975f68953f9719248fda441f07eba9a13` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-sc-deterministic-v1.effect.sexp` | 780 | `228c9d76` | `b5a958c505d68dcf368325c173d2f59b2f8d456ad5f7e2c81b799e3185842a95` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-sc-deterministic-v1.effect.trace` | 13,331 | `228c9d76` | `9be4b6b43a009dc89c80077c77779658fbbef46841342c65f958d92078c9bd82` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-sc-deterministic-v1.overlay.sexp` | 467 | `228c9d76` | `4ebcad03db78b60b7e6e5b880be0567ad26f288a2f982f45134a0e909550e8e2` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-walk-implicit-v1.walk.lab` | 598 | `228c9d76` | `9d81e28145455324bf7819eb658b63f47993775593d27eda02e514de8f939178` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-walk-implicit-v1.walk.sexp` | 743 | `228c9d76` | `b37cccfb9a46f845dfb7eb042db8b766f10aaf2826cd884ea71629b318c9dd47` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-walk-implicit-v1.walk.trace` | 15,352 | `228c9d76` | `a7ff24bfe57587c8dd938c6e4afbf714a9128f14b25d164e4a6fffeabedc64ec` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-svade-v1.alternative.sexp` | 415 | `228c9d76` | `d59aa11ddd0f0d7f415991129498ba14269641514d85584555122dd165a91277` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-svade-v1.effect.sexp` | 758 | `228c9d76` | `c0be97c26a5916ab3077c8da4ec782f483b576cce99d98a045bf3606e98ebd79` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-svade-v1.effect.trace` | 11,302 | `228c9d76` | `3d0543a9628307bd33c855d0ac6a223bdd0fdea9d8b57194612b13fba611342d` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-sv39-v1.alternative.sexp` | 426 | `228c9d76` | `be7a6ee2fb0de63a4a73c33fa8b11af892fe082341f7fd41366571c74e973abf` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-sv39-v1.effect.sexp` | 756 | `228c9d76` | `e3fcb81dfd18842a640668e557a9462400393a636988c20ec33356b7efcbbe8e` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-sv39-v1.effect.trace` | 11,144 | `228c9d76` | `63511c3c2af28882586cbbcaa48a4953ff25b860cab3c05e36727b2c5563d11c` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-sstc-v2.effect.sexp` | 756 | `228c9d76` | `00d12501bf11812960cef101cc06259f2f9694f07ad3e49f7943076f13c83a4a` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-sstc-v2.effect.trace` | 25,773 | `228c9d76` | `2b6738588b6160695e1f3296e0f19fb17c3bc3851d52689404b02e4048806f33` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-sstc-v2.overlay.sexp` | 794 | `228c9d76` | `d7339892462ec7c7c5df6ee737ac1cb9a5e67f11ecc2fca67c10ac965cb5e513` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-zicntr-v3.effect.sexp` | 760 | `228c9d76` | `f88c7702baa48e9d363eb2283f4e88eba559fb00e95b9d17e334ce0402436b05` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-zicntr-v3.effect.trace` | 27,617 | `228c9d76` | `896814f3f54e1a2bf9af3de7a61e4dac6f831921e7e946c67c28c39362913570` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-zicntr-v3.overlay.sexp` | 786 | `228c9d76` | `166549fa4649e49f271e51d97f04ed508c7ded578fa4f18aa10de010752042d1` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-csr-set-v3.effect.sexp` | 762 | `5c3d6737` | `a8a3857752a455bbffa45cb4dee175dcbc1cf9dd1ec63ac6339c51d43ed28d5a` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-csr-set-v3.effect.trace` | 14,236 | `5c3d6737` | `2a82805291293290c84cdd0e70ed95e0a29e7596610c0f6d5928849902dcb798` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-csr-set-v3.overlay.sexp` | 928 | `5c3d6737` | `f65bce6d8d900cf892603f51fcd0d02b6dea57e6eb4a4b5c5f04888194647c57` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-csr-set-v4.effect.sexp` | 762 | `de59798e` | `16890b628428500d6028d666e73a8aa19629a5628936734a6599af31397e587b` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-csr-set-v4.effect.trace` | 14,236 | `de59798e` | `2a82805291293290c84cdd0e70ed95e0a29e7596610c0f6d5928849902dcb798` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-csr-set-v4.overlay.sexp` | 928 | `b11ec8d0` | `1b1c623464d3b4c01f77d8fdac8478b8b7bbc5e4d4abf4d55fb1354d36c33350` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-atomic-misalign-v2.alternative.sexp` | 477 | `8234ccc1` | `52a3d9cfc0cf141ce038b353725682968e491ae361ec06d9806b970df51c58ae` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-atomic-misalign-v2.effect.sexp` | 778 | `de59798e` | `91e04fbdca2cd586ce84660f944de2fd84b88946b831e86b67d71e499417b8f9` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-atomic-misalign-v2.effect.trace` | 16,635 | `de59798e` | `85b509da3bc0c171a208755c36c27e65785dec2d29cecb0ef311792475c6bee5` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-composition-v2.overlay.sexp` | 574 | `8234ccc1` | `a1fbe48b6bc04f151c0ecea54b6c31740a05eef56db85a5265a059eab35c4e1c` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-counters-v3.overlay.sexp` | 602 | `8234ccc1` | `df0a93e24ca07f2a8f99aa970b4f2f44e7c13d298f26e4b2d2d696d632130dc2` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-fault-priority-v2.alternative.sexp` | 420 | `8234ccc1` | `9d00e39fd56c85396ca68dffd4eb4cba9aaa38dc41fd8c7193707f511348f6c6` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-fault-priority-v2.effect.sexp` | 776 | `de59798e` | `ccb4f9156bc7757d99b11156c9bc6dee21b154e04a29db357a841e0eefcae42a` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-fault-priority-v2.effect.trace` | 24,896 | `de59798e` | `143925c3dded74208406f106a7b11489e6d1c09bf7666c1ab1d0289ef76980b8` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-no-h-v2.alternative.sexp` | 424 | `8234ccc1` | `940733b86a3910b9e7f8648edc6b154f2c6721d2737208e4cb4cb42e569e76ed` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-no-h-v2.effect.sexp` | 754 | `de59798e` | `a18e659a41f8b444c174489d347d20277ea68c0ee658d48873a62144a2fa4a7a` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-no-h-v2.effect.trace` | 1,631 | `de59798e` | `da7e2d3ec2310825c7415db8432a330855b2dd9b08c8a561c0d807ad72837abb` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-no-pmp-v2.alternative.sexp` | 497 | `8234ccc1` | `62e9e51763c00f2caae10417285db16497f896bc634ce6b333c704f51a0a6b12` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-no-pmp-v2.effect.sexp` | 758 | `de59798e` | `210ede82217edfadfd9a3c52aa08f81d7bd7f34455120f5fc7642eb2c54f1f57` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-no-pmp-v2.effect.trace` | 3,433 | `de59798e` | `81f8cc9309da7f2057b1f83d4e57665682eaee50d2df88375610ee307ceb9bc4` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-priv-forms-v2.overlay.sexp` | 448 | `8234ccc1` | `2cdf4ae9096002d3d58994f3ddf5b8a1eea4a7f7f04cd3030db018836a760311` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-priv-insns-v2.overlay.sexp` | 413 | `8234ccc1` | `73fd9aa3aefd90e4e5f1c3d8dee22b575da812f41e1ce99e0add7ec79d8bd95a` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-priv-modes-v2.alternative.sexp` | 510 | `8234ccc1` | `6c59e33526e3cc044643804dfd6fedf39c32630300bd32875e6b872bc25f3b9d` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-priv-modes-v2.effect.sexp` | 767 | `de59798e` | `964e0ac52c833865e0c3e9009bdbf4b59fac94f785c2f8768c34e18c43e1a552` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-priv-modes-v2.effect.trace` | 9,448 | `de59798e` | `7fb9123be3e36d04fbba596322fe49f975f68953f9719248fda441f07eba9a13` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-reservation-v2.effect.sexp` | 770 | `de59798e` | `e92a47fef1f3e017d04c88d05c3148c300bb2d6fb82d3a8c9b3fa7a72ded1949` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-reservation-v2.effect.trace` | 15,676 | `de59798e` | `2cd31190af0b199ea576e6d0f4f998c1904b8b0ca0adf72e2edc229d79a640d3` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-reservation-v2.overlay.sexp` | 470 | `8234ccc1` | `46719f1cef0a7d0fd3cc1ebec51188713ad5f2e316456e2c131d864540e3cc0f` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-sc-deterministic-v2.effect.sexp` | 780 | `de59798e` | `faf8fb81ad92006f1645d2f2a800f25022a046596a9e390b354e49f6ba5801d7` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-sc-deterministic-v2.effect.trace` | 13,331 | `de59798e` | `9be4b6b43a009dc89c80077c77779658fbbef46841342c65f958d92078c9bd82` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-sc-deterministic-v2.overlay.sexp` | 467 | `8234ccc1` | `30745959b0b40798cfb983be4b5f8683659cb7d98e73428d70773923c7ddb97f` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-sstc-v3.effect.sexp` | 756 | `de59798e` | `d3ad84aefd09c7a10efe88229e76208e65dcba791d19b0973cb90b2afbedf11f` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-sstc-v3.effect.trace` | 25,773 | `de59798e` | `2b6738588b6160695e1f3296e0f19fb17c3bc3851d52689404b02e4048806f33` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-sstc-v3.overlay.sexp` | 794 | `8234ccc1` | `240049bfe5a8fda57357f30ff584b3d29d0d7064be824b0108de2d81186b435e` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-sv39-v2.alternative.sexp` | 426 | `8234ccc1` | `fd213642b59560f2b5400a9809db96d0277efecff29d325a3a47b84d5f73240a` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-sv39-v2.effect.sexp` | 756 | `de59798e` | `203caeb527e68380987e6e286f52ebd103c1c53ddb061103ef863a9de87d5897` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-sv39-v2.effect.trace` | 11,144 | `de59798e` | `63511c3c2af28882586cbbcaa48a4953ff25b860cab3c05e36727b2c5563d11c` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-svade-v2.alternative.sexp` | 415 | `8234ccc1` | `b2ee4e6f187ded8260a8d78fb5a6d13cc98d163c33a99eb2fb88be48cf9c479e` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-svade-v2.effect.sexp` | 758 | `de59798e` | `f09d0184c55c77a7a2deb24c162956191e4d685ec776a120ad16c0276a4ec543` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-svade-v2.effect.trace` | 11,302 | `de59798e` | `3d0543a9628307bd33c855d0ac6a223bdd0fdea9d8b57194612b13fba611342d` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-walk-implicit-v2.walk.lab` | 598 | `de59798e` | `9d81e28145455324bf7819eb658b63f47993775593d27eda02e514de8f939178` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-walk-implicit-v2.walk.sexp` | 743 | `de59798e` | `f2f5f9081af69972c038b358996381dbc60891b8edbf2e10a69eac212b8881d7` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-walk-implicit-v2.walk.trace` | 15,352 | `de59798e` | `a7ff24bfe57587c8dd938c6e4afbf714a9128f14b25d164e4a6fffeabedc64ec` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-zicntr-v4.effect.sexp` | 760 | `de59798e` | `cb4c25f488542a7820a6d052cdcea9a37b2ba188cc1f2b9c4fe4bdec03d81c70` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-zicntr-v4.effect.trace` | 27,617 | `de59798e` | `896814f3f54e1a2bf9af3de7a61e4dac6f831921e7e946c67c28c39362913570` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-zicntr-v4.overlay.sexp` | 786 | `8234ccc1` | `a5b94f831efa136b978b45d3950ea63166e8b297ae405b7178c76a5b368b4d5d` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-atomic-misalign-v3.alternative.sexp` | 477 | `95a60f99` | `b81044b40d09a4574494da41f9560977d2bf9d76d78f75435e5013391b966059` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-composition-v3.overlay.sexp` | 574 | `95a60f99` | `e52d2152884ee880fdeda53bb6bd1c143deed9ece798ba658d0518ab5107f503` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-counters-v4.overlay.sexp` | 602 | `95a60f99` | `3a81dcac00a79d1942341b79e1a3a95cfa2567643618f677c9a89c848d6316de` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-csr-set-v5.overlay.sexp` | 928 | `95a60f99` | `4ad43e557127a2ea2df0545b004f9cc9817c20f23817c2d402ffeb3b6ae36e55` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-fault-priority-v3.alternative.sexp` | 420 | `95a60f99` | `6b1363937e35dcd98fb9697c4d2b5b154b8b9750c0ad985c589205d1b36541cf` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-no-h-v3.alternative.sexp` | 424 | `95a60f99` | `589488ad9d37935223a1de8659647af55feeb85f65c44dac480c3d50976f0eec` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-no-pmp-v3.alternative.sexp` | 497 | `95a60f99` | `7a89fa2c550c4cf35568a8c4c787d8ba507091b4d8bc1e03fe36f3b4e34406a6` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-priv-forms-v3.overlay.sexp` | 448 | `95a60f99` | `5ae85577846452c7aad68cb7fa6a83a08c7ed6c5b0cd73da4c796919b2bfdb53` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-priv-insns-v3.overlay.sexp` | 413 | `95a60f99` | `9412d149d1cfbf7846a35e9fefb3c622d01294a81be7c78e4e7187b43aed591e` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-priv-modes-v3.alternative.sexp` | 510 | `95a60f99` | `7daa82f3be62c7d3d8d2a4bd0007a3f0b92e1a2628c86bf42b27126ae422fe54` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-reservation-v3.overlay.sexp` | 470 | `95a60f99` | `f0e9eba43709924268df35d8fd4db4230db6e3dd7f961c818f706d067cd88c27` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-sc-deterministic-v3.overlay.sexp` | 467 | `95a60f99` | `5c8c4ddaa3ea00724569c70b5df5bb7f3ab271216e116ae7707f1bff2b766c29` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-sstc-v4.overlay.sexp` | 794 | `95a60f99` | `f24d619415cdbe9f10ba05c002ebd7e6524947821c64b820ffa75e6a1f98b626` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-sv39-v3.alternative.sexp` | 426 | `95a60f99` | `346cf31584795920d613b0171a813ea3611c1d55f9ba77b3aa2499901751a760` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-svade-v3.alternative.sexp` | 415 | `95a60f99` | `1b54edcbd601c19cc9e0f4db6567e70a3c4c50d14911cad995252e4dc44086f5` |
| `profiles/rv64gc-lab-v0/reference/rv64gc-zicntr-v5.overlay.sexp` | 786 | `95a60f99` | `db101e49d7178f831891f23bb6ae66040cf369d7184d7d5709ee6f4b55fa5ab1` |

## Cases whose captures stayed local

Since 2026-11-24 a capture is not tracked: its outcome record is, with each file's size and digest and the command that makes it again. So the 42 cases
that version 2 credited, and that left when `mcountinhibit` joined the CSR set (`P4-SYSTEM.26` c, 2026-12-24), are listed by that record (the last,
`rv64gc-m-forms-v9`, left with slice e, which credited its successor). The commit holds it, and the
declaration beside it. "Bytes" is what the record's files add up to; 13 of the records
also hold the files of their case's measured effect or page walk. To run one again, check out the commit its record names as `declaration_commit`.

| Case | Requirement | Holds it now | Bytes | Last commit | `outcome.sexp` sha256 |
| --- | --- | --- | --- | --- | --- |
| `rv64gc-alu-imm-v4` | `REQ-D-ALU-IMM` | `rv64gc-alu-imm-v5` | 100,521 | `95a60f99` | `456d67e8ae0d494b6d8d9cfd760e04cc08c8406b48fa3302f797055b66909a03` |
| `rv64gc-alu-reg-v4` | `REQ-D-ALU-REG` | `rv64gc-alu-reg-v5` | 96,586 | `95a60f99` | `87b242372190089e39f0117cf98a5fb473ff6da095cc8ff7a14ba6cbf2747323` |
| `rv64gc-atomic-misalign-v3` | `REQ-D-ATOMIC-MISALIGN` | `rv64gc-atomic-misalign-v4` | 231,531 | `95a60f99` | `dabe87def2cb0c26d2dd6aafbaffb806694531ef89577e8d899bb51121c48116` |
| `rv64gc-atomics-v3` | `REQ-GC-ATOMICS` | `rv64gc-atomics-v4` | 267,320 | `95a60f99` | `d21fd141c3dc692a8d59e1949cba5fc10cb7809460697d5fa1a7d7fa4493ea19` |
| `rv64gc-c-forms-v3` | `REQ-GC-C` | `rv64gc-c-forms-v4` | 262,400 | `95a60f99` | `b764d6e66dfe41bbad4cdbba172f212a01b78c105f4a290dd980f1496cb19a3f` |
| `rv64gc-composition-v3` | `REQ-D-GC-COMPOSITION` | `rv64gc-composition-v4` | 111,680 | `95a60f99` | `960e47dad35d6e590b8137ad322d13e25277a0e85b607b4c17a94402e88358ce` |
| `rv64gc-counters-v4` | `REQ-GC-COUNTERS` | `rv64gc-counters-v5` | 136,222 | `95a60f99` | `e077b7b2d76ebd7a4066c15b6fe01b7f0f5f020a852c9c1a7a1d0e5264ac2512` |
| `rv64gc-csr-access-v4` | `REQ-GC-CSR-ACCESS` | `rv64gc-csr-access-v5` | 148,989 | `95a60f99` | `0eb6381d628c2ebb433e75040f422ae45a3c87da6e4f2b771a0cbec2117f3ee6` |
| `rv64gc-csr-set-v5` | `REQ-D-CSR-SET` | `rv64gc-csr-set-v6` | 297,336 | `95a60f99` | `7203033b9efd12e52019432d9a7fd0e85bdd037686cca98a56614e3d07155e95` |
| `rv64gc-d-forms-v3` | `REQ-GC-D` | `rv64gc-d-forms-v4` | 342,516 | `95a60f99` | `a4af6e66e22238faf256775c7040a31dd3282375c51e219f571042f68652268c` |
| `rv64gc-ecall-ebreak-v4` | `REQ-D-ECALL-EBREAK` | `rv64gc-ecall-ebreak-v5` | 170,250 | `95a60f99` | `762c925de0aace3aff31dd09a5dfb6e60dc96b080ea2b67a9f37bef04bbbc601` |
| `rv64gc-endian-v3` | `REQ-D-ENDIAN` | `rv64gc-endian-v4` | 109,701 | `95a60f99` | `699facb80637e5ba6cf54e54186305d63d11d71b1f643ab1751e94728eb5d099` |
| `rv64gc-ext-closure-v3` | `REQ-D-EXT-CLOSURE` | `rv64gc-ext-closure-v4` | 124,483 | `95a60f99` | `465053e18f73651b3c035d6d4a36977bd3d19e7f5ce4796d3a039467039395a3` |
| `rv64gc-f-forms-v3` | `REQ-GC-F` | `rv64gc-f-forms-v4` | 334,077 | `95a60f99` | `2bf7d84c6f5cd52fa054f20488105ceca8a76d51694958197a6c461a545af538` |
| `rv64gc-fault-priority-v3` | `REQ-D-FAULT-PRIORITY` | `rv64gc-fault-priority-v4` | 304,827 | `95a60f99` | `19745f8f3025b7f7494d2db0614f14282f5f93e614d0518074ba3701f4ad6bc1` |
| `rv64gc-fence-v3` | `REQ-D-FENCE` | `rv64gc-fence-v4` | 110,642 | `95a60f99` | `dcb8a4d0db15b73f8ae58bb57a6fb6f5873c8ee77611117ae2ac07e26091f157` |
| `rv64gc-fencei-v4` | `REQ-GC-FENCEI` | `rv64gc-fencei-v5` | 93,709 | `95a60f99` | `473fa70f2702a33d6e1af950c47e11de99bec50c42d8d2cd10e5c0b660a26b61` |
| `rv64gc-ialign-16-v4` | `REQ-D-IALIGN-16` | `rv64gc-ialign-16-v5` | 90,393 | `95a60f99` | `0dc435ca9b6004704372cac403dfbe2a352c8cd46edcaeda05c2fe8a5c63fb27` |
| `rv64gc-jalr-lsb-v4` | `REQ-D-JALR-LSB` | `rv64gc-jalr-lsb-v5` | 96,931 | `95a60f99` | `e8940a54162da4a96b57e3200b76d629fdf5adf899afb83280b49c1b1c6616cd` |
| `rv64gc-load-ext-v4` | `REQ-D-LOAD-EXT` | `rv64gc-load-ext-v5` | 106,032 | `95a60f99` | `ebc99fe1f207c58b21653e94cb05c7b113f509dbbdd4b61030bf244ad5bf6029` |
| `rv64gc-load-x0-v4` | `REQ-D-LOAD-X0` | `rv64gc-load-x0-v5` | 137,997 | `95a60f99` | `3389944abaee7fe52eb25e4c329a22dd17d76146393425de397d1de75a1b76da` |
| `rv64gc-lui-auipc-v4` | `REQ-D-LUI-AUIPC` | `rv64gc-lui-auipc-v5` | 92,166 | `95a60f99` | `0062a1c31ae04584a0968edcc8e3dc773c32b8306d760065fe721773e4f86d3a` |
| `rv64gc-no-delay-slots-v4` | `REQ-D-NO-DELAY-SLOTS` | `rv64gc-no-delay-slots-v5` | 101,544 | `95a60f99` | `4d5a7e1dea4c084c9251cbd1e6c11a2b7c0809011bec1d27435c225eab9b908d` |
| `rv64gc-no-h-v3` | `REQ-D-NO-H` | `rv64gc-no-h-v4` | 96,904 | `95a60f99` | `32af827f6694e756146958feb5bed59b1e6dc3cf4564e1ef4ff0467b783bc637` |
| `rv64gc-no-pmp-v3` | `REQ-D-NO-PMP` | `rv64gc-no-pmp-v4` | 109,868 | `95a60f99` | `95e3d751bdfe67d6ebfb8e227047b9008c2b2cf8123f50e9ec50de2ed217956c` |
| `rv64gc-partial-progress-v3` | `REQ-GC-PARTIAL-PROGRESS` | `rv64gc-partial-progress-v4` | 196,144 | `95a60f99` | `50c66a21f08cfca3974fb8aedc94675d6dfb68ceb48de4f609a8d735b32e1049` |
| `rv64gc-priv-forms-v3` | `REQ-GC-PRIV-INSNS` | `rv64gc-priv-forms-v4` | 305,297 | `95a60f99` | `ebfb3844c4bf471aef7635cc167596aebcd415f810b129b86bfdec867bdef92b` |
| `rv64gc-priv-insns-v3` | `REQ-D-PRIV-INSNS` | `rv64gc-priv-insns-v4` | 98,615 | `95a60f99` | `77f3a5b33a79d84c2812ee4c0127c33d813a4521a2b4860659820a2a0e946126` |
| `rv64gc-priv-modes-v3` | `REQ-D-PRIV-MODES` | `rv64gc-priv-modes-v4` | 166,554 | `95a60f99` | `95433e186083c30fac50fd4c4c3ce59a39943d58fa6cc3b1e38f23e018c131e8` |
| `rv64gc-priv-revision-v3` | `REQ-D-PRIV-REVISION` | `rv64gc-priv-revision-v4` | 104,362 | `95a60f99` | `bf6c625b2eeba8fd6cf3da7f0aba3271a58eb38cfeef4293deffefc99b8ba7db` |
| `rv64gc-reservation-v3` | `REQ-D-RESERVATION` | `rv64gc-reservation-v4` | 225,731 | `95a60f99` | `4f2b65296e62cefc76ff0133b740739cb5436bc09a8cb749da18e83d2eb57d74` |
| `rv64gc-rvwmo-v3` | `REQ-D-RVWMO` | `rv64gc-rvwmo-v4` | 105,300 | `95a60f99` | `9b306ab3b72e83998bcc82ece08ab91d5592278cf370b9bf7001acbe7e4b317a` |
| `rv64gc-sc-deterministic-v3` | `REQ-D-SC-DETERMINISTIC` | `rv64gc-sc-deterministic-v4` | 205,500 | `95a60f99` | `72006661c353bafb64fddce85f1ef1736a9af174248b64a637656eaa28a89904` |
| `rv64gc-shamt-v4` | `REQ-D-SHAMT` | `rv64gc-shamt-v5` | 102,395 | `95a60f99` | `e9334bebfa13c599960b2165dd624c9acccc443991d38eea6f05eb20324de5d5` |
| `rv64gc-sstc-v4` | `REQ-D-SSTC` | `rv64gc-sstc-v5` | 317,252 | `95a60f99` | `1f016766a2d3caa220e0dd8ba2b3d5670c73dbd9a512c244daa07cfb1a6b8f95` |
| `rv64gc-sv39-v3` | `REQ-D-SV39` | `rv64gc-sv39-v4` | 182,146 | `95a60f99` | `f2b7b277536219aa12b1853e83ba36836727dca9ddd948938a0bc10915382ef9` |
| `rv64gc-svade-v3` | `REQ-D-SVADE` | `rv64gc-svade-v4` | 185,662 | `95a60f99` | `4deab95920c943419ca04d4255639cead21375ea52c69ae6bd4844084c7d89f5` |
| `rv64gc-walk-implicit-v3` | `REQ-D-WALK-IMPLICIT` | `rv64gc-walk-implicit-v4` | 158,213 | `95a60f99` | `f4366a7a6671cacdcd7b5484f09a74fa920197c16bb0d090179ad29e6d3bf081` |
| `rv64gc-wsuffix-v4` | `REQ-D-WSUFFIX` | `rv64gc-wsuffix-v5` | 98,885 | `95a60f99` | `6112e6dbd6189113362c6f120636010876200ff5ae59196f34fb16e638b3f885` |
| `rv64gc-xlen-forms-v6` | `REQ-D-XLEN` | `rv64gc-xlen-forms-v7` | 109,143 | `95a60f99` | `8e258d04b0b701d91ab271cdc9faa7ad226be50171d6c8b1d3145655af21b184` |
| `rv64gc-zicntr-v5` | `REQ-D-ZICNTR` | `rv64gc-zicntr-v6` | 315,551 | `95a60f99` | `5f0c2ed584300a39e0ca4b06dd109349bfffea8d41f43337b72e632a9ef39511` |
| `rv64gc-m-forms-v9` | `REQ-GC-M` | `rv64gc-m-forms-v10` | 117,294 | `14f7fdbe` | `e6b4502735964325429c5de49560b217eec5d97887a87a4ea3c934a339d135c3` |
