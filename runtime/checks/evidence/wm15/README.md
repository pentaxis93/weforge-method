# WM-15 mission routing trial evidence

Retained so acceptance condition 3 can be inspected by a reader who was not
present. Source revision `6baadf1` and later; `codex-cli 0.154.0`,
`claude 2.1.274 (Claude Code)`. All dispatches were standalone through the
source launcher `./bin/weforge-run`, never the installed placement. The
installed operator configuration was not read or modified by any trial.

`configs/` holds the exact disposable configuration bytes; `briefs/` the exact
brief each caller received; `rationales/` each caller and assessor response
verbatim; `routes/` the resolved route evidence retained at dispatch.
Candidate A and B are byte-identical apart from the `established` assignment,
which is the operator-reassignment variable.

## Trial rounds

| Round | Reference at | Callers | Tier agreement | Effort agreement |
|---|---|---|---|---|
| 1 (`trialA`/`trialB`, 5 missions) | `601c30b` | codex gpt-5.6-terra, claude claude-opus-5 | 4 of 5 | not compared |
| 2 (`retrialA`/`retrialB`, 4 missions) | `93ad577` | same | 4 of 4 | 1 of 4 |
| 3 (`trial3A`/`trial3B`, 7 missions) | `dc9fa64` | same | 6 of 7 | 7 of 7 |

Round 1 split on an unbuilt-reporting-capability mission (`foundational` versus
`open`); `93ad577` added a positive `foundational` criterion. Round 2 confirmed
the tier repair and exposed the effort axis as unreproducible; `dc9fa64` added
the brief-to-reasoning-shape conversion. Round 3 confirms effort reproduced on
all seven missions, including the two that previously split.

Round 3 tier split on P4, judging whether a fixed acceptance-condition set tests
the right things. The Claude caller answered `open`, citing the sentence added in
`dc9fa64` that a choice which may alter a stated rule or required outcome is
decision latitude. The Codex caller answered `established` and stated plainly
that it supplied its own boundary rule. The reference therefore decides this
case and one caller did not locate the deciding sentence, so the residual defect
is discoverability rather than an undefined boundary. It is recorded, not repaired.

## Digests

SHA-256 of every retained file, and of the reference the callers read.

```
f2614dcd3a1c88429a4910dc3e4f5d1b271043bd4a9b45e86f74f20ecb359855  methodologies/superpowers/skills/weforge-superpowers/references/routing.md
be59ae11e8843081e905c95192a3e07a47d975a7c87fce16d09ce95bb52ff0cf  runtime/checks/evidence/wm15/briefs/retrialA.txt
298e4f627afa5689ae9d8d039be7447618d62594d122ae202218c6134454935f  runtime/checks/evidence/wm15/briefs/retrialB.txt
fc4b51dda5acb384a55727b582416b564378a1cd57fdbc94eaa5036bf18b3e0f  runtime/checks/evidence/wm15/briefs/trial3A.txt
1742f143e61a7d546dda0571881758112b776d13f48ecf0e609d1de5f21289d4  runtime/checks/evidence/wm15/briefs/trial3B.txt
0dd88793f0b4d49c7ec7e21b48104eb3181e48ff84a40b043c9060782815634b  runtime/checks/evidence/wm15/briefs/trialA.txt
5289635514b9dabc6436bad94c16528e955e0584834748e1d3c563fc04b33779  runtime/checks/evidence/wm15/briefs/trialB.txt
ac9c5f7d3c897f838d66c365189987ee3318f70717355b723895b6b13faacdc8  runtime/checks/evidence/wm15/configs/candidate-A.json
0c6dc29b2947d3a5dafea97fabcca14bd3147569243664710c1067e816361f58  runtime/checks/evidence/wm15/configs/candidate-B.json
2cca0da2335196cda54f48001e7da56d7c0f2692d96acb8929a1db0650c24909  runtime/checks/evidence/wm15/configs/wm15-routing.json
a89cb299e4796f009df09742ae0953ec927a33ba9173453f17de139ea7b97d15  runtime/checks/evidence/wm15/rationales/retrialA.md
8ea7d25b4a49fa3fe16cf860ce098a9fd761660d0e93eb2df14221928f5bacf4  runtime/checks/evidence/wm15/rationales/retrialB.md
c282b07da552c421f8e0f4caf01a5330cbcb35981d46cab6b8212f936c8fb5c3  runtime/checks/evidence/wm15/rationales/review2.md
fa131864b7438e16ee68429ad6571a9fa2b96f81cb648dbb16469caf5838223f  runtime/checks/evidence/wm15/rationales/review.md
ae65c17f13a848f39417968ecfd7f9923643d83e70423b7ea7ab48c4cf482c61  runtime/checks/evidence/wm15/rationales/trial3A.md
5082d847aa8c6dfbcf7f1d1cae50f1b74c5d7da4d17193d06da5e4e0a66e86a2  runtime/checks/evidence/wm15/rationales/trial3B.md
196aab046c075b2b964cf23fcd6ddf0acc8848cad0dbf9cf17f4fc344f20fb69  runtime/checks/evidence/wm15/rationales/trialA.md
a18b0380763111412300723f1d491f841f54bfeb509cc460bdded1ec041daef4  runtime/checks/evidence/wm15/rationales/trialB.md
118c5e02facc94508d9dcb6834392dda18e79222d403858c4ab907a8f297954b  runtime/checks/evidence/wm15/README.md
ffa284523554e6545c5688e58687b1284182104fefbf959d00fe4cb25a584875  runtime/checks/evidence/wm15/routes/docrepair.json
f90019a4ed2bb94554b3b5753f80fda79c9c9af656ced0d49821d269c90e65cf  runtime/checks/evidence/wm15/routes/legacycov.json
18e208befac12e9005e631d54666093a6e6c2abfcd236c32144aa738b95c75c3  runtime/checks/evidence/wm15/routes/repair.json
c96452db831a33b1b9f08175f3a04be89c67c7b067f545e7e846d91936895f3a  runtime/checks/evidence/wm15/routes/retrialA.json
17227fa753269770ffe5609ae5568dfe991f49f2a71515e7fe411899da9e7e56  runtime/checks/evidence/wm15/routes/retrialB.json
94fa00c3e9d5758c230f1031a9864d66894baa388b3959154896e83c9c7f7fdf  runtime/checks/evidence/wm15/routes/review2.json
e2fed866d6c5efb99b623b118fc84602ec440ab4ea524ad2d0816d4628d9ff8a  runtime/checks/evidence/wm15/routes/review.json
ff4bfca2243317d1d74f93a6af80dfebe7d2a7039687e78a1637bcd20315261b  runtime/checks/evidence/wm15/routes/task2b.json
8e3095245b8b2233415c5acc942a1b39f523705b2e9283a40d545c6f3001469f  runtime/checks/evidence/wm15/routes/task2.json
6b90e3bcbc45afc16567584c164c2dfb55b40e8db283735d8fa9341de9b73410  runtime/checks/evidence/wm15/routes/task3.json
d669cbe83bed91a8073480887eb4742cfdbe1d16e99ea8b623c4cfa59ac1d6fd  runtime/checks/evidence/wm15/routes/trial3A.json
4b2ffd12f1382c89cb87ebcd8e910200a82fcceb289c028c968c0420a864e4d5  runtime/checks/evidence/wm15/routes/trial3B.json
1fc51608c9cdf7820abc94f82bbea4d13a4ac79875d7d8491a4806e09832495c  runtime/checks/evidence/wm15/routes/trialA.json
cd810956f1cdd93f935bac0111b4c83eee89cc7b1f1cd070fac483d0d56c51ee  runtime/checks/evidence/wm15/routes/trialB.json
```
