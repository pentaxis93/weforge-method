# WM-15 mission routing trial evidence

Retained so acceptance condition 3 can be inspected by a reader who was not
present. Source revision `6ddc656` and later; `codex-cli 0.154.0`,
`claude 2.1.274 (Claude Code)`. All dispatches were standalone through the
source launcher `./bin/weforge-run`, never the installed placement, which
predates schema 3. No trial read or modified the installed operator
configuration.

## What is retained, and what is not

| Directory | Contents |
|---|---|
| `configs/` | exact disposable configuration bytes |
| `briefs/` | the exact brief each trial caller received |
| `rationales/` | each caller and assessor response, verbatim |
| `routes/` | resolved route evidence retained at dispatch, 15 dispatches |
| `execution/` | `launch.json` and `observation.json` per dispatch |

NOT retained: the raw worker stdout transcripts, about 7.0 MB across the 15
dispatches. They are worker reasoning streams rather than routing evidence,
and retaining them would be disproportionate in a methodology repository. The
routing-relevant content of each run, its resolved route, launch identity,
served observations, exit code and terminal process-group state, is retained
in `routes/` and `execution/`. An assessment that needs the transcripts cannot
be completed from this directory; that is a deliberate bound, not an oversight.

Briefs and configs contain absolute session paths exactly as dispatched. They
are not secrets, but they record this environment layout and are not portable.
They are kept unedited so each brief still hashes to what the caller received.

## Trial rounds

| Round | Reference at | Callers | Tier agreement | Effort agreement |
|---|---|---|---|---|
| 1 (`trialA`/`trialB`, 5 missions) | `601c30b` | codex gpt-5.6-terra, claude claude-opus-5 | 4 of 5 | not compared |
| 2 (`retrialA`/`retrialB`, 4 missions) | `93ad577` | same | 4 of 4 | 1 of 4 |
| 3 (`trial3A`/`trial3B`, 7 missions) | `dc9fa64` | same | 6 of 7 | 7 of 7 |

Candidate A and B are byte-identical apart from the `established` assignment,
which is the operator-reassignment variable: the same mission at the same tier
and effort resolved to codex gpt-5.6-terra under A and claude claude-opus-5
under B, with no methodology edit.

Round 1 split on an unbuilt-reporting-capability mission (`foundational` versus
`open`); `93ad577` added a positive `foundational` criterion. Round 2 confirmed
the tier repair and exposed the effort axis as unreproducible; `dc9fa64` added
the brief-to-reasoning-shape conversion. Round 3 confirms effort reproduced on
all seven missions, including the two that previously split.

Round 3 tier split on P4, judging whether a fixed acceptance-condition set tests
the right things. The Claude caller answered `open`, citing the sentence added in
`dc9fa64` that a choice which may alter a stated rule or required outcome is
decision latitude. The Codex caller answered `established` and stated plainly
that it supplied its own boundary rule. The reference decides this case and one
caller did not locate the deciding sentence, so the residual defect is
discoverability rather than an undefined boundary. It is recorded, not repaired.

`routes/task1.json` is the only category-shaped route here. It was dispatched
before the migration landed and is retained as historical evidence of the shape
the change replaced.

## Digests

SHA-256 of the reference the callers read, and of every retained file. This
README is excluded because it cannot contain its own digest.

WM-19 moved this directory from `runtime/checks/evidence/wm15/` to
`docs/evidence/wm15/` with the runtime's retirement; the paths below are the
original ones. The reference file's digest names its revision at the time, not
the current file.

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
c4235626ba2210582434d56f6058ed09602de88c0c7aead115318571147dbd56  runtime/checks/evidence/wm15/execution/docrepair.launch.json
63998bf700066d444eb790d350bed046743b179c9b3f71dc5011c1ebfd972960  runtime/checks/evidence/wm15/execution/docrepair.observation.json
783ad6a5804523294db29a80125e4beed27ca7f4c41d65cb15b32bf0a6482f7a  runtime/checks/evidence/wm15/execution/legacycov.launch.json
e64cf51c683a7e514cb48909e88fef4c5eddebde2b75c706c5f748a86a66143b  runtime/checks/evidence/wm15/execution/legacycov.observation.json
36e51ae700378b56b63b9393a4497531a14d949e72d98b2f9bfece62919d7b7f  runtime/checks/evidence/wm15/execution/repair.launch.json
ab5ecde3981766149b228511ce37a9694141ecf9789aa9b04f85b24c1729df0b  runtime/checks/evidence/wm15/execution/repair.observation.json
76b4ee623c94bd5fe61998ebde1997f9b0e6248bf69e4bc2b673acac8fcb7452  runtime/checks/evidence/wm15/execution/retrialA.launch.json
3679374caa0d5bd676672d5ce5e660fb9df3d6539765f4b8dae8c7ac16357df5  runtime/checks/evidence/wm15/execution/retrialA.observation.json
6295755fa65a19dece065be7b33ae2f494f60f869f88e3d05a294d512ff0abd6  runtime/checks/evidence/wm15/execution/retrialB.launch.json
601c62a9b58af376d414a79118a540c00ff014f8acf8fc8f32d8d2247c8bf1f7  runtime/checks/evidence/wm15/execution/retrialB.observation.json
630f493346ac1cd72a381903ed3e7fa81ca69b3c6b0fb7bdf003a01484b816a4  runtime/checks/evidence/wm15/execution/review2.launch.json
e368af8ba7729f6afedffb524c2b935edc0ce697e61e1ebc05a0fcceeffd4c72  runtime/checks/evidence/wm15/execution/review2.observation.json
c31dea00b0dcc7dfee0e4e5dff9d08b536ed707900b122e9580b9e2c66dce458  runtime/checks/evidence/wm15/execution/review.launch.json
0b57da62730ab74e15c264b189324a66532435a1254a74d0dde8dbb604ed18fa  runtime/checks/evidence/wm15/execution/review.observation.json
57b7765b9eb81fec7289347cdfa35d686ad697432a946701ab36c93177eea538  runtime/checks/evidence/wm15/execution/task1.launch.json
6dce19806b42476a7d9744cef1ffa3dbf8cf9ba63730f8de43e63efdccc495d8  runtime/checks/evidence/wm15/execution/task1.observation.json
d65e83cc613dff4d2769088056735fce94f39a539aba3bab14c1a5003e71f0c6  runtime/checks/evidence/wm15/execution/task2b.launch.json
dee38f9191504cceb0e044b8249d8825bb23f89d2fae497d0158e5d35fb40050  runtime/checks/evidence/wm15/execution/task2b.observation.json
44c97431debd7ec98e914899af080f5c2d2411f964809a7df5d2e9dc3b58a1a5  runtime/checks/evidence/wm15/execution/task2.launch.json
0621e0c258834436e327b52483dafb420b1a1bc7eddbe04c797b7215445732f3  runtime/checks/evidence/wm15/execution/task2.observation.json
a8f1b9171af852f73e43cd361aa1896d303983776f68af590cf4faa160d27689  runtime/checks/evidence/wm15/execution/task3.launch.json
547a933c7aa1cd8ab058282dce7c8464a1940ac222f5d27a59ff3048fd0495dc  runtime/checks/evidence/wm15/execution/task3.observation.json
ad2ec33a0a10e12ff664bafb06454fa73d71cffe6b86138cda448714864c9022  runtime/checks/evidence/wm15/execution/trial3A.launch.json
eeb2d0e12a495c6c34f2867b97d98a77ff2f77534cb2cb582723bf9916787cf2  runtime/checks/evidence/wm15/execution/trial3A.observation.json
599357f73d31a132e9876a0a1e353d95641cb23dc0d18805fa43362d8130bcef  runtime/checks/evidence/wm15/execution/trial3B.launch.json
585cb44cb145113f111bdf37193e55a9931be8e1b7ba3c3a786a451ec939a829  runtime/checks/evidence/wm15/execution/trial3B.observation.json
5e8c99a11f7b9f5ce7a59cb2251834c099eafecf30d44fcf118a2af2d136d57a  runtime/checks/evidence/wm15/execution/trialA.launch.json
b532a844d1f6ce5b13f0bfbb3ed0e0cd64a440d8211fa21f6023a77cd735edc2  runtime/checks/evidence/wm15/execution/trialA.observation.json
012cc742dbbf39fc28776c51cea7c8c19671ae1ea33a2d68881d45854b424ad3  runtime/checks/evidence/wm15/execution/trialB.launch.json
2a0796746b1b81c2d2a87fcbab17749df3502d1df7eb6d36601e90c6ee6f4f9f  runtime/checks/evidence/wm15/execution/trialB.observation.json
a89cb299e4796f009df09742ae0953ec927a33ba9173453f17de139ea7b97d15  runtime/checks/evidence/wm15/rationales/retrialA.md
8ea7d25b4a49fa3fe16cf860ce098a9fd761660d0e93eb2df14221928f5bacf4  runtime/checks/evidence/wm15/rationales/retrialB.md
c282b07da552c421f8e0f4caf01a5330cbcb35981d46cab6b8212f936c8fb5c3  runtime/checks/evidence/wm15/rationales/review2.md
fa131864b7438e16ee68429ad6571a9fa2b96f81cb648dbb16469caf5838223f  runtime/checks/evidence/wm15/rationales/review.md
ae65c17f13a848f39417968ecfd7f9923643d83e70423b7ea7ab48c4cf482c61  runtime/checks/evidence/wm15/rationales/trial3A.md
5082d847aa8c6dfbcf7f1d1cae50f1b74c5d7da4d17193d06da5e4e0a66e86a2  runtime/checks/evidence/wm15/rationales/trial3B.md
196aab046c075b2b964cf23fcd6ddf0acc8848cad0dbf9cf17f4fc344f20fb69  runtime/checks/evidence/wm15/rationales/trialA.md
a18b0380763111412300723f1d491f841f54bfeb509cc460bdded1ec041daef4  runtime/checks/evidence/wm15/rationales/trialB.md
ffa284523554e6545c5688e58687b1284182104fefbf959d00fe4cb25a584875  runtime/checks/evidence/wm15/routes/docrepair.json
f90019a4ed2bb94554b3b5753f80fda79c9c9af656ced0d49821d269c90e65cf  runtime/checks/evidence/wm15/routes/legacycov.json
18e208befac12e9005e631d54666093a6e6c2abfcd236c32144aa738b95c75c3  runtime/checks/evidence/wm15/routes/repair.json
c96452db831a33b1b9f08175f3a04be89c67c7b067f545e7e846d91936895f3a  runtime/checks/evidence/wm15/routes/retrialA.json
17227fa753269770ffe5609ae5568dfe991f49f2a71515e7fe411899da9e7e56  runtime/checks/evidence/wm15/routes/retrialB.json
94fa00c3e9d5758c230f1031a9864d66894baa388b3959154896e83c9c7f7fdf  runtime/checks/evidence/wm15/routes/review2.json
e2fed866d6c5efb99b623b118fc84602ec440ab4ea524ad2d0816d4628d9ff8a  runtime/checks/evidence/wm15/routes/review.json
4ca406d8b79db171480136dae58e32d7eadb4f6e699f52607f93ef2dcf460927  runtime/checks/evidence/wm15/routes/task1.json
ff4bfca2243317d1d74f93a6af80dfebe7d2a7039687e78a1637bcd20315261b  runtime/checks/evidence/wm15/routes/task2b.json
8e3095245b8b2233415c5acc942a1b39f523705b2e9283a40d545c6f3001469f  runtime/checks/evidence/wm15/routes/task2.json
6b90e3bcbc45afc16567584c164c2dfb55b40e8db283735d8fa9341de9b73410  runtime/checks/evidence/wm15/routes/task3.json
d669cbe83bed91a8073480887eb4742cfdbe1d16e99ea8b623c4cfa59ac1d6fd  runtime/checks/evidence/wm15/routes/trial3A.json
4b2ffd12f1382c89cb87ebcd8e910200a82fcceb289c028c968c0420a864e4d5  runtime/checks/evidence/wm15/routes/trial3B.json
1fc51608c9cdf7820abc94f82bbea4d13a4ac79875d7d8491a4806e09832495c  runtime/checks/evidence/wm15/routes/trialA.json
cd810956f1cdd93f935bac0111b4c83eee89cc7b1f1cd070fac483d0d56c51ee  runtime/checks/evidence/wm15/routes/trialB.json
```
