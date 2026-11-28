<!-- research-repo-tools/run-report/v4 -->
# CDT release-signal timings

Run: `a1976285eeff217f9c8a6828b824746be31b726776ab0d6940adb633b984d023`

Evidence: [run payload](runs/runs/a1976285eeff217f9c8a6828b824746be31b726776ab0d6940adb633b984d023/run.json) ·
[evidence envelope](runs/runs/a1976285eeff217f9c8a6828b824746be31b726776ab0d6940adb633b984d023/evidence.json).

Initial baseline for benchmark series `cdt-release-signal`. Timings include uncertainty intervals. The revision identifies the base commit and the source
SHA-256 identifies the measured working-tree snapshot.

## cdt

Semantic contract: cdt-2d-release-signal-v1. Collection session: `085e7fca280548be84a1998332e5b16d`.
Collection interval (Unix ns): 1795863675683318000–1795863987963499000.
Acquisition: newly collected.

- current: available — inside declared release interval; release v0.2.0; revision `70cecc65d5d6e5c8223c0042ead9403a792e3fdf`.
  Source SHA-256: `cc9132a12e4c1edfd4f1b1ea1f15b41fb14413b9715f294ea854b48196fe56bf`; harness SHA-256:
  `86bdb32727f958573e5fc8ce4ae595b2c4b1fe58b319bd646469ae300f9f48f7`; scientific gate: passed.

### Mean (ns)

<table>
<thead>
<tr>
<th>Workload</th>
<th>Current</th>
</tr>
</thead>
<tbody>
<tr>
<td>cdt&#95;generation&#95;2d/open&#95;strip&#95;large/336</td>
<td>3.28083e+07 ns [3.25511e+07, 3.30905e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;generation&#95;2d/open&#95;strip&#95;medium/200</td>
<td>1.84175e+07 ns [1.83797e+07, 1.84527e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;generation&#95;2d/open&#95;strip&#95;small/96</td>
<td>8.1607e+06 ns [8.13534e+06, 8.18802e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;generation&#95;2d/toroidal&#95;medium/120</td>
<td>1.56944e+08 ns [1.56508e+08, 1.57471e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;generation&#95;2d/toroidal&#95;small/64</td>
<td>5.9052e+07 ns [5.87228e+07, 5.94438e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;local&#95;finalization&#95;by&#95;slices&#95;2d/16</td>
<td>3.00505e+06 ns [2.99442e+06, 3.01545e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;local&#95;finalization&#95;by&#95;slices&#95;2d/32</td>
<td>3.10659e+06 ns [3.06246e+06, 3.16301e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;local&#95;finalization&#95;by&#95;slices&#95;2d/64</td>
<td>3.21088e+06 ns [3.19119e+06, 3.23869e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;local&#95;finalization&#95;by&#95;slices&#95;2d/8</td>
<td>3.03422e+06 ns [3.02018e+06, 3.05304e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;metropolis&#95;2d/open&#95;strip&#95;small/30</td>
<td>2.25556e+08 ns [2.22954e+08, 2.28368e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;metropolis&#95;2d/open&#95;strip&#95;tiny/12</td>
<td>2.55863e+07 ns [2.55293e+07, 2.56454e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;move&#95;attempts&#95;2d/EdgeFlip/342</td>
<td>2.52906e+06 ns [2.51757e+06, 2.54125e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;move&#95;attempts&#95;2d/Move13Add/240</td>
<td>1.6995e+06 ns [1.69273e+06, 1.70584e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;move&#95;attempts&#95;2d/Move22/342</td>
<td>2.50221e+06 ns [2.49781e+06, 2.50685e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;move&#95;attempts&#95;2d/Move31Remove/242</td>
<td>1.4609e+06 ns [1.44394e+06, 1.47949e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/cold&#95;view/open&#95;strip&#95;medium</td>
<td>2.03184e+06 ns [2.02332e+06, 2.04089e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/cold&#95;view/toroidal&#95;medium</td>
<td>1.6355e+06 ns [1.62961e+06, 1.64192e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/cold&#95;view/toroidal&#95;probe</td>
<td>1.07594e+07 ns [1.06695e+07, 1.08483e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/commit&#95;32&#95;attempts/open&#95;strip&#95;medium</td>
<td>1.09884e+08 ns [1.07921e+08, 1.1194e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/commit&#95;32&#95;attempts/toroidal&#95;medium</td>
<td>1.051e+08 ns [1.04952e+08, 1.05249e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/commit&#95;32&#95;attempts/toroidal&#95;probe</td>
<td>5.6683e+08 ns [5.62938e+08, 5.72133e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/discard&#95;32&#95;attempts/open&#95;strip&#95;medium</td>
<td>1.06146e+08 ns [1.05697e+08, 1.06629e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/discard&#95;32&#95;attempts/toroidal&#95;medium</td>
<td>1.06045e+08 ns [1.05491e+08, 1.06655e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/discard&#95;32&#95;attempts/toroidal&#95;probe</td>
<td>5.64888e+08 ns [5.63092e+08, 5.6681e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/warm&#95;view/open&#95;strip&#95;medium</td>
<td>1.2427 ns [1.23972, 1.24624] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/warm&#95;view/toroidal&#95;medium</td>
<td>1.24376 ns [1.24205, 1.24543] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/warm&#95;view/toroidal&#95;probe</td>
<td>1.24556 ns [1.24196, 1.25085] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/open&#95;strip&#95;medium&#95;EdgeFlip/342</td>
<td>2.54546e+06 ns [2.52003e+06, 2.57875e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/open&#95;strip&#95;medium&#95;Move13Add/342</td>
<td>1.34945e+06 ns [1.34645e+06, 1.35289e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/open&#95;strip&#95;medium&#95;Move22/342</td>
<td>2.5367e+06 ns [2.52153e+06, 2.55118e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/open&#95;strip&#95;medium&#95;Move31Remove/342</td>
<td>51784.4 ns [51614.1, 51935.1] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/toroidal&#95;medium&#95;EdgeFlip/240</td>
<td>2.37273e+06 ns [2.36393e+06, 2.38179e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/toroidal&#95;medium&#95;Move13Add/240</td>
<td>1.71309e+06 ns [1.70646e+06, 1.71907e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/toroidal&#95;medium&#95;Move22/240</td>
<td>2.39848e+06 ns [2.38855e+06, 2.40877e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/toroidal&#95;medium&#95;Move31Remove/240</td>
<td>1.44571e+06 ns [1.44193e+06, 1.44991e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/toroidal&#95;probe&#95;EdgeFlip/1024</td>
<td>1.41373e+07 ns [1.40477e+07, 1.42603e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/toroidal&#95;probe&#95;Move13Add/1024</td>
<td>7.10441e+06 ns [7.06037e+06, 7.15347e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/toroidal&#95;probe&#95;Move22/1024</td>
<td>1.37503e+07 ns [1.37107e+07, 1.37904e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/toroidal&#95;probe&#95;Move31Remove/1024</td>
<td>5.91004e+06 ns [5.89406e+06, 5.92411e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;random&#95;move&#95;attempt&#95;budget&#95;2d/open&#95;strip&#95;small/30</td>
<td>1.30088e+08 ns [1.29238e+08, 1.30761e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;random&#95;move&#95;attempt&#95;budget&#95;2d/open&#95;strip&#95;tiny/12</td>
<td>3.87418e+07 ns [3.85132e+07, 3.90249e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;random&#95;move&#95;attempt&#95;budget&#95;2d/toroidal&#95;tiny/24</td>
<td>1.28504e+08 ns [1.28105e+08, 1.29023e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;single&#95;metropolis&#95;proposal&#95;2d/open&#95;strip&#95;medium/342</td>
<td>2.32045e+07 ns [2.30996e+07, 2.33214e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;single&#95;metropolis&#95;proposal&#95;2d/toroidal&#95;medium/240</td>
<td>3.01645e+07 ns [2.99596e+07, 3.04029e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;single&#95;metropolis&#95;proposal&#95;2d/toroidal&#95;probe/1024</td>
<td>4.14963e+08 ns [4.12912e+08, 4.17344e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;state&#95;dependent&#95;policy&#95;2d/single&#95;metropolis&#95;proposal</td>
<td>2.79089e+07 ns [2.77597e+07, 2.80591e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;successful&#95;local&#95;finalization&#95;2d/toroidal&#95;large/386</td>
<td>2.27123e+06 ns [2.26756e+06, 2.27552e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;successful&#95;local&#95;finalization&#95;2d/toroidal&#95;medium/242</td>
<td>1.4326e+06 ns [1.42861e+06, 1.43663e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;successful&#95;local&#95;finalization&#95;2d/toroidal&#95;small/130</td>
<td>804737 ns [798037, 811257] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;validation&#95;2d/open&#95;strip&#95;large/594</td>
<td>1.56776e+07 ns [1.56376e+07, 1.572e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;validation&#95;2d/open&#95;strip&#95;medium/342</td>
<td>8.86954e+06 ns [8.83491e+06, 8.91312e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;validation&#95;2d/open&#95;strip&#95;small/154</td>
<td>3.89846e+06 ns [3.89348e+06, 3.90319e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;validation&#95;2d/toroidal&#95;medium/240</td>
<td>1.22454e+07 ns [1.21905e+07, 1.2306e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;validation&#95;2d/toroidal&#95;small/128</td>
<td>3.98973e+06 ns [3.97551e+06, 4.00392e+06] (0.95 confidence)</td>
</tr>
</tbody>
</table>

### Median (ns)

<table>
<thead>
<tr>
<th>Workload</th>
<th>Current</th>
</tr>
</thead>
<tbody>
<tr>
<td>cdt&#95;generation&#95;2d/open&#95;strip&#95;large/336</td>
<td>3.25978e+07 ns [3.24328e+07, 3.33299e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;generation&#95;2d/open&#95;strip&#95;medium/200</td>
<td>1.84445e+07 ns [1.8358e+07, 1.84577e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;generation&#95;2d/open&#95;strip&#95;small/96</td>
<td>8.15785e+06 ns [8.12006e+06, 8.18616e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;generation&#95;2d/toroidal&#95;medium/120</td>
<td>1.5686e+08 ns [1.56323e+08, 1.57253e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;generation&#95;2d/toroidal&#95;small/64</td>
<td>5.88063e+07 ns [5.85278e+07, 5.95156e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;local&#95;finalization&#95;by&#95;slices&#95;2d/16</td>
<td>3.00495e+06 ns [2.99037e+06, 3.02168e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;local&#95;finalization&#95;by&#95;slices&#95;2d/32</td>
<td>3.07888e+06 ns [3.04917e+06, 3.15221e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;local&#95;finalization&#95;by&#95;slices&#95;2d/64</td>
<td>3.19974e+06 ns [3.19227e+06, 3.21522e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;local&#95;finalization&#95;by&#95;slices&#95;2d/8</td>
<td>3.02902e+06 ns [3.01412e+06, 3.04257e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;metropolis&#95;2d/open&#95;strip&#95;small/30</td>
<td>2.23705e+08 ns [2.2158e+08, 2.30277e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;metropolis&#95;2d/open&#95;strip&#95;tiny/12</td>
<td>2.5584e+07 ns [2.54885e+07, 2.56821e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;move&#95;attempts&#95;2d/EdgeFlip/342</td>
<td>2.52697e+06 ns [2.51296e+06, 2.54495e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;move&#95;attempts&#95;2d/Move13Add/240</td>
<td>1.70328e+06 ns [1.68922e+06, 1.70745e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;move&#95;attempts&#95;2d/Move22/342</td>
<td>2.5015e+06 ns [2.49559e+06, 2.5089e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;move&#95;attempts&#95;2d/Move31Remove/242</td>
<td>1.45123e+06 ns [1.4392e+06, 1.49321e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/cold&#95;view/open&#95;strip&#95;medium</td>
<td>2.03112e+06 ns [2.0212e+06, 2.0443e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/cold&#95;view/toroidal&#95;medium</td>
<td>1.63585e+06 ns [1.62676e+06, 1.64239e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/cold&#95;view/toroidal&#95;probe</td>
<td>1.07729e+07 ns [1.06062e+07, 1.09094e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/commit&#95;32&#95;attempts/open&#95;strip&#95;medium</td>
<td>1.0943e+08 ns [1.06638e+08, 1.1315e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/commit&#95;32&#95;attempts/toroidal&#95;medium</td>
<td>1.05126e+08 ns [1.04895e+08, 1.05307e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/commit&#95;32&#95;attempts/toroidal&#95;probe</td>
<td>5.65018e+08 ns [5.61792e+08, 5.6852e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/discard&#95;32&#95;attempts/open&#95;strip&#95;medium</td>
<td>1.05854e+08 ns [1.05503e+08, 1.06923e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/discard&#95;32&#95;attempts/toroidal&#95;medium</td>
<td>1.05768e+08 ns [1.05048e+08, 1.07011e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/discard&#95;32&#95;attempts/toroidal&#95;probe</td>
<td>5.64848e+08 ns [5.61488e+08, 5.67479e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/warm&#95;view/open&#95;strip&#95;medium</td>
<td>1.24235 ns [1.23785, 1.24563] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/warm&#95;view/toroidal&#95;medium</td>
<td>1.24397 ns [1.24108, 1.24633] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/warm&#95;view/toroidal&#95;probe</td>
<td>1.24304 ns [1.24137, 1.24634] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/open&#95;strip&#95;medium&#95;EdgeFlip/342</td>
<td>2.52766e+06 ns [2.51483e+06, 2.57235e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/open&#95;strip&#95;medium&#95;Move13Add/342</td>
<td>1.34795e+06 ns [1.34512e+06, 1.35325e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/open&#95;strip&#95;medium&#95;Move22/342</td>
<td>2.54513e+06 ns [2.50914e+06, 2.55762e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/open&#95;strip&#95;medium&#95;Move31Remove/342</td>
<td>51794.2 ns [51588.5, 51993.6] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/toroidal&#95;medium&#95;EdgeFlip/240</td>
<td>2.36987e+06 ns [2.35936e+06, 2.39019e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/toroidal&#95;medium&#95;Move13Add/240</td>
<td>1.71436e+06 ns [1.70479e+06, 1.72152e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/toroidal&#95;medium&#95;Move22/240</td>
<td>2.3967e+06 ns [2.38549e+06, 2.41084e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/toroidal&#95;medium&#95;Move31Remove/240</td>
<td>1.44498e+06 ns [1.43985e+06, 1.45052e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/toroidal&#95;probe&#95;EdgeFlip/1024</td>
<td>1.41014e+07 ns [1.4019e+07, 1.41904e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/toroidal&#95;probe&#95;Move13Add/1024</td>
<td>7.10148e+06 ns [7.02382e+06, 7.15086e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/toroidal&#95;probe&#95;Move22/1024</td>
<td>1.37552e+07 ns [1.36857e+07, 1.38058e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/toroidal&#95;probe&#95;Move31Remove/1024</td>
<td>5.91072e+06 ns [5.8951e+06, 5.93345e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;random&#95;move&#95;attempt&#95;budget&#95;2d/open&#95;strip&#95;small/30</td>
<td>1.30281e+08 ns [1.29558e+08, 1.31064e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;random&#95;move&#95;attempt&#95;budget&#95;2d/open&#95;strip&#95;tiny/12</td>
<td>3.85557e+07 ns [3.84751e+07, 3.90334e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;random&#95;move&#95;attempt&#95;budget&#95;2d/toroidal&#95;tiny/24</td>
<td>1.28392e+08 ns [1.27878e+08, 1.28792e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;single&#95;metropolis&#95;proposal&#95;2d/open&#95;strip&#95;medium/342</td>
<td>2.31415e+07 ns [2.30533e+07, 2.33594e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;single&#95;metropolis&#95;proposal&#95;2d/toroidal&#95;medium/240</td>
<td>3.00917e+07 ns [2.98907e+07, 3.03699e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;single&#95;metropolis&#95;proposal&#95;2d/toroidal&#95;probe/1024</td>
<td>4.15081e+08 ns [4.11969e+08, 4.1624e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;state&#95;dependent&#95;policy&#95;2d/single&#95;metropolis&#95;proposal</td>
<td>2.79084e+07 ns [2.76763e+07, 2.81435e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;successful&#95;local&#95;finalization&#95;2d/toroidal&#95;large/386</td>
<td>2.2684e+06 ns [2.26627e+06, 2.27738e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;successful&#95;local&#95;finalization&#95;2d/toroidal&#95;medium/242</td>
<td>1.43236e+06 ns [1.42647e+06, 1.43801e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;successful&#95;local&#95;finalization&#95;2d/toroidal&#95;small/130</td>
<td>806288 ns [793643, 814888] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;validation&#95;2d/open&#95;strip&#95;large/594</td>
<td>1.56533e+07 ns [1.56411e+07, 1.57317e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;validation&#95;2d/open&#95;strip&#95;medium/342</td>
<td>8.84652e+06 ns [8.82581e+06, 8.89848e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;validation&#95;2d/open&#95;strip&#95;small/154</td>
<td>3.89927e+06 ns [3.89317e+06, 3.90466e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;validation&#95;2d/toroidal&#95;medium/240</td>
<td>1.22431e+07 ns [1.21556e+07, 1.23031e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;validation&#95;2d/toroidal&#95;small/128</td>
<td>3.99234e+06 ns [3.96938e+06, 4.01369e+06] (0.95 confidence)</td>
</tr>
</tbody>
</table>
