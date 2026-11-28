<!-- research-repo-tools/run-report/v4 -->
# CDT release-signal timings

Run: `dfe86b85ef8d0b029372c5f0bf81581109d3e06bfd5856b830eab9d176aa6121`

Evidence: [run payload](runs/runs/dfe86b85ef8d0b029372c5f0bf81581109d3e06bfd5856b830eab9d176aa6121/run.json) ·
[evidence envelope](runs/runs/dfe86b85ef8d0b029372c5f0bf81581109d3e06bfd5856b830eab9d176aa6121/evidence.json).

Initial baseline for benchmark series `cdt-release-signal`. Timings include uncertainty intervals. The revision identifies the base commit and the source
SHA-256 identifies the measured working-tree snapshot.

## cdt

Semantic contract: cdt-2d-release-signal-v1. Collection session: `f2ff2e306cc845cfb2a8158a17cbaf8a`.
Collection interval (Unix ns): 1795867242449703000–1795867555480223000.
Acquisition: newly collected.

- current: available — inside declared release interval; release v0.2.0; revision `1c9c8fec9a3d95d6e3d1564d289f39d85e148163`.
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
<td>3.1957e+07 ns [3.18963e+07, 3.20043e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;generation&#95;2d/open&#95;strip&#95;medium/200</td>
<td>1.80916e+07 ns [1.79922e+07, 1.8184e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;generation&#95;2d/open&#95;strip&#95;small/96</td>
<td>7.87123e+06 ns [7.84985e+06, 7.89254e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;generation&#95;2d/toroidal&#95;medium/120</td>
<td>1.56732e+08 ns [1.56398e+08, 1.57114e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;generation&#95;2d/toroidal&#95;small/64</td>
<td>5.87992e+07 ns [5.86731e+07, 5.89584e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;local&#95;finalization&#95;by&#95;slices&#95;2d/16</td>
<td>3.08591e+06 ns [3.06912e+06, 3.10253e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;local&#95;finalization&#95;by&#95;slices&#95;2d/32</td>
<td>3.13972e+06 ns [3.11541e+06, 3.16855e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;local&#95;finalization&#95;by&#95;slices&#95;2d/64</td>
<td>3.22942e+06 ns [3.22523e+06, 3.23362e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;local&#95;finalization&#95;by&#95;slices&#95;2d/8</td>
<td>3.03468e+06 ns [3.0246e+06, 3.04469e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;metropolis&#95;2d/open&#95;strip&#95;small/30</td>
<td>2.27255e+08 ns [2.23533e+08, 2.31459e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;metropolis&#95;2d/open&#95;strip&#95;tiny/12</td>
<td>2.59348e+07 ns [2.58255e+07, 2.60643e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;move&#95;attempts&#95;2d/EdgeFlip/342</td>
<td>2.54027e+06 ns [2.52977e+06, 2.55331e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;move&#95;attempts&#95;2d/Move13Add/240</td>
<td>1.69952e+06 ns [1.69686e+06, 1.70267e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;move&#95;attempts&#95;2d/Move22/342</td>
<td>2.52614e+06 ns [2.51866e+06, 2.53776e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;move&#95;attempts&#95;2d/Move31Remove/242</td>
<td>1.42337e+06 ns [1.42129e+06, 1.42562e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/cold&#95;view/open&#95;strip&#95;medium</td>
<td>2.03552e+06 ns [2.02844e+06, 2.04342e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/cold&#95;view/toroidal&#95;medium</td>
<td>1.66056e+06 ns [1.64717e+06, 1.67454e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/cold&#95;view/toroidal&#95;probe</td>
<td>1.06775e+07 ns [1.05855e+07, 1.07812e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/commit&#95;32&#95;attempts/open&#95;strip&#95;medium</td>
<td>1.06973e+08 ns [1.06593e+08, 1.07508e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/commit&#95;32&#95;attempts/toroidal&#95;medium</td>
<td>1.05849e+08 ns [1.05437e+08, 1.06308e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/commit&#95;32&#95;attempts/toroidal&#95;probe</td>
<td>5.65892e+08 ns [5.62935e+08, 5.69547e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/discard&#95;32&#95;attempts/open&#95;strip&#95;medium</td>
<td>1.06923e+08 ns [1.06386e+08, 1.07486e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/discard&#95;32&#95;attempts/toroidal&#95;medium</td>
<td>1.07004e+08 ns [1.05921e+08, 1.08178e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/discard&#95;32&#95;attempts/toroidal&#95;probe</td>
<td>5.63066e+08 ns [5.60299e+08, 5.66408e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/warm&#95;view/open&#95;strip&#95;medium</td>
<td>1.24897 ns [1.24461, 1.25416] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/warm&#95;view/toroidal&#95;medium</td>
<td>1.24829 ns [1.24508, 1.25318] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/warm&#95;view/toroidal&#95;probe</td>
<td>1.24843 ns [1.24466, 1.25301] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/open&#95;strip&#95;medium&#95;EdgeFlip/342</td>
<td>2.53528e+06 ns [2.53113e+06, 2.54083e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/open&#95;strip&#95;medium&#95;Move13Add/342</td>
<td>1.35585e+06 ns [1.35101e+06, 1.36037e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/open&#95;strip&#95;medium&#95;Move22/342</td>
<td>2.52359e+06 ns [2.52075e+06, 2.52745e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/open&#95;strip&#95;medium&#95;Move31Remove/342</td>
<td>51827.3 ns [51599.1, 52039.5] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/toroidal&#95;medium&#95;EdgeFlip/240</td>
<td>2.39641e+06 ns [2.38403e+06, 2.41217e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/toroidal&#95;medium&#95;Move13Add/240</td>
<td>1.71341e+06 ns [1.70559e+06, 1.72405e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/toroidal&#95;medium&#95;Move22/240</td>
<td>2.38646e+06 ns [2.37887e+06, 2.3945e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/toroidal&#95;medium&#95;Move31Remove/240</td>
<td>1.45637e+06 ns [1.45263e+06, 1.45986e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/toroidal&#95;probe&#95;EdgeFlip/1024</td>
<td>1.3844e+07 ns [1.37029e+07, 1.40567e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/toroidal&#95;probe&#95;Move13Add/1024</td>
<td>7.13236e+06 ns [7.10045e+06, 7.16277e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/toroidal&#95;probe&#95;Move22/1024</td>
<td>1.36727e+07 ns [1.36058e+07, 1.37567e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/toroidal&#95;probe&#95;Move31Remove/1024</td>
<td>5.89757e+06 ns [5.88973e+06, 5.90574e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;random&#95;move&#95;attempt&#95;budget&#95;2d/open&#95;strip&#95;small/30</td>
<td>1.25766e+08 ns [1.25192e+08, 1.26525e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;random&#95;move&#95;attempt&#95;budget&#95;2d/open&#95;strip&#95;tiny/12</td>
<td>3.97114e+07 ns [3.92515e+07, 4.02967e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;random&#95;move&#95;attempt&#95;budget&#95;2d/toroidal&#95;tiny/24</td>
<td>1.3158e+08 ns [1.3069e+08, 1.32572e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;single&#95;metropolis&#95;proposal&#95;2d/open&#95;strip&#95;medium/342</td>
<td>2.28294e+07 ns [2.271e+07, 2.2967e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;single&#95;metropolis&#95;proposal&#95;2d/toroidal&#95;medium/240</td>
<td>2.9708e+07 ns [2.95841e+07, 2.98205e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;single&#95;metropolis&#95;proposal&#95;2d/toroidal&#95;probe/1024</td>
<td>4.14116e+08 ns [4.12481e+08, 4.16165e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;state&#95;dependent&#95;policy&#95;2d/single&#95;metropolis&#95;proposal</td>
<td>2.81165e+07 ns [2.79615e+07, 2.82626e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;successful&#95;local&#95;finalization&#95;2d/toroidal&#95;large/386</td>
<td>2.32064e+06 ns [2.30959e+06, 2.331e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;successful&#95;local&#95;finalization&#95;2d/toroidal&#95;medium/242</td>
<td>1.4414e+06 ns [1.43647e+06, 1.44649e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;successful&#95;local&#95;finalization&#95;2d/toroidal&#95;small/130</td>
<td>804411 ns [801165, 808121] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;validation&#95;2d/open&#95;strip&#95;large/594</td>
<td>1.53499e+07 ns [1.52574e+07, 1.5515e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;validation&#95;2d/open&#95;strip&#95;medium/342</td>
<td>8.74585e+06 ns [8.70441e+06, 8.8129e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;validation&#95;2d/open&#95;strip&#95;small/154</td>
<td>3.83522e+06 ns [3.80379e+06, 3.87983e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;validation&#95;2d/toroidal&#95;medium/240</td>
<td>1.22355e+07 ns [1.2175e+07, 1.23024e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;validation&#95;2d/toroidal&#95;small/128</td>
<td>4.01317e+06 ns [4.0022e+06, 4.02344e+06] (0.95 confidence)</td>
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
<td>3.19604e+07 ns [3.19354e+07, 3.20288e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;generation&#95;2d/open&#95;strip&#95;medium/200</td>
<td>1.80926e+07 ns [1.79937e+07, 1.82358e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;generation&#95;2d/open&#95;strip&#95;small/96</td>
<td>7.87607e+06 ns [7.84149e+06, 7.89978e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;generation&#95;2d/toroidal&#95;medium/120</td>
<td>1.56573e+08 ns [1.56302e+08, 1.57084e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;generation&#95;2d/toroidal&#95;small/64</td>
<td>5.87241e+07 ns [5.86497e+07, 5.89085e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;local&#95;finalization&#95;by&#95;slices&#95;2d/16</td>
<td>3.08719e+06 ns [3.05814e+06, 3.10786e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;local&#95;finalization&#95;by&#95;slices&#95;2d/32</td>
<td>3.12517e+06 ns [3.106e+06, 3.16757e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;local&#95;finalization&#95;by&#95;slices&#95;2d/64</td>
<td>3.22882e+06 ns [3.22275e+06, 3.23608e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;local&#95;finalization&#95;by&#95;slices&#95;2d/8</td>
<td>3.03437e+06 ns [3.0205e+06, 3.04919e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;metropolis&#95;2d/open&#95;strip&#95;small/30</td>
<td>2.22819e+08 ns [2.22043e+08, 2.35088e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;metropolis&#95;2d/open&#95;strip&#95;tiny/12</td>
<td>2.58892e+07 ns [2.57707e+07, 2.60701e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;move&#95;attempts&#95;2d/EdgeFlip/342</td>
<td>2.5322e+06 ns [2.52488e+06, 2.55158e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;move&#95;attempts&#95;2d/Move13Add/240</td>
<td>1.69841e+06 ns [1.69686e+06, 1.70174e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;move&#95;attempts&#95;2d/Move22/342</td>
<td>2.51947e+06 ns [2.51729e+06, 2.52772e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;move&#95;attempts&#95;2d/Move31Remove/242</td>
<td>1.42315e+06 ns [1.42014e+06, 1.42638e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/cold&#95;view/open&#95;strip&#95;medium</td>
<td>2.03502e+06 ns [2.0246e+06, 2.04388e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/cold&#95;view/toroidal&#95;medium</td>
<td>1.65938e+06 ns [1.63684e+06, 1.68193e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/cold&#95;view/toroidal&#95;probe</td>
<td>1.06059e+07 ns [1.05448e+07, 1.08709e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/commit&#95;32&#95;attempts/open&#95;strip&#95;medium</td>
<td>1.06713e+08 ns [1.06506e+08, 1.07174e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/commit&#95;32&#95;attempts/toroidal&#95;medium</td>
<td>1.05681e+08 ns [1.05212e+08, 1.0653e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/commit&#95;32&#95;attempts/toroidal&#95;probe</td>
<td>5.65151e+08 ns [5.619e+08, 5.67894e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/discard&#95;32&#95;attempts/open&#95;strip&#95;medium</td>
<td>1.0684e+08 ns [1.06162e+08, 1.07949e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/discard&#95;32&#95;attempts/toroidal&#95;medium</td>
<td>1.06541e+08 ns [1.05644e+08, 1.08839e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/discard&#95;32&#95;attempts/toroidal&#95;probe</td>
<td>5.61918e+08 ns [5.58792e+08, 5.65565e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/warm&#95;view/open&#95;strip&#95;medium</td>
<td>1.2465 ns [1.24294, 1.2543] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/warm&#95;view/toroidal&#95;medium</td>
<td>1.24624 ns [1.24435, 1.24911] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/warm&#95;view/toroidal&#95;probe</td>
<td>1.24603 ns [1.24328, 1.25216] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/open&#95;strip&#95;medium&#95;EdgeFlip/342</td>
<td>2.53271e+06 ns [2.53028e+06, 2.53787e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/open&#95;strip&#95;medium&#95;Move13Add/342</td>
<td>1.35635e+06 ns [1.3501e+06, 1.36268e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/open&#95;strip&#95;medium&#95;Move22/342</td>
<td>2.5223e+06 ns [2.52032e+06, 2.52523e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/open&#95;strip&#95;medium&#95;Move31Remove/342</td>
<td>51873.7 ns [51584, 52133.4] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/toroidal&#95;medium&#95;EdgeFlip/240</td>
<td>2.39026e+06 ns [2.37801e+06, 2.40727e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/toroidal&#95;medium&#95;Move13Add/240</td>
<td>1.70934e+06 ns [1.70293e+06, 1.71719e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/toroidal&#95;medium&#95;Move22/240</td>
<td>2.38415e+06 ns [2.37287e+06, 2.39939e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/toroidal&#95;medium&#95;Move31Remove/240</td>
<td>1.45799e+06 ns [1.45125e+06, 1.46128e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/toroidal&#95;probe&#95;EdgeFlip/1024</td>
<td>1.3776e+07 ns [1.36311e+07, 1.38657e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/toroidal&#95;probe&#95;Move13Add/1024</td>
<td>7.13346e+06 ns [7.09173e+06, 7.17517e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/toroidal&#95;probe&#95;Move22/1024</td>
<td>1.36518e+07 ns [1.35671e+07, 1.37256e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/toroidal&#95;probe&#95;Move31Remove/1024</td>
<td>5.89708e+06 ns [5.88567e+06, 5.9088e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;random&#95;move&#95;attempt&#95;budget&#95;2d/open&#95;strip&#95;small/30</td>
<td>1.25418e+08 ns [1.25042e+08, 1.26213e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;random&#95;move&#95;attempt&#95;budget&#95;2d/open&#95;strip&#95;tiny/12</td>
<td>3.94352e+07 ns [3.90317e+07, 4.02428e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;random&#95;move&#95;attempt&#95;budget&#95;2d/toroidal&#95;tiny/24</td>
<td>1.31238e+08 ns [1.30304e+08, 1.32557e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;single&#95;metropolis&#95;proposal&#95;2d/open&#95;strip&#95;medium/342</td>
<td>2.27501e+07 ns [2.2658e+07, 2.30344e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;single&#95;metropolis&#95;proposal&#95;2d/toroidal&#95;medium/240</td>
<td>2.97281e+07 ns [2.95723e+07, 2.98523e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;single&#95;metropolis&#95;proposal&#95;2d/toroidal&#95;probe/1024</td>
<td>4.1359e+08 ns [4.11983e+08, 4.15399e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;state&#95;dependent&#95;policy&#95;2d/single&#95;metropolis&#95;proposal</td>
<td>2.81428e+07 ns [2.78708e+07, 2.83167e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;successful&#95;local&#95;finalization&#95;2d/toroidal&#95;large/386</td>
<td>2.325e+06 ns [2.30697e+06, 2.33431e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;successful&#95;local&#95;finalization&#95;2d/toroidal&#95;medium/242</td>
<td>1.44203e+06 ns [1.43679e+06, 1.44481e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;successful&#95;local&#95;finalization&#95;2d/toroidal&#95;small/130</td>
<td>803323 ns [799822, 809516] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;validation&#95;2d/open&#95;strip&#95;large/594</td>
<td>1.5264e+07 ns [1.52454e+07, 1.53095e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;validation&#95;2d/open&#95;strip&#95;medium/342</td>
<td>8.72046e+06 ns [8.70081e+06, 8.73939e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;validation&#95;2d/open&#95;strip&#95;small/154</td>
<td>3.81371e+06 ns [3.79486e+06, 3.85239e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;validation&#95;2d/toroidal&#95;medium/240</td>
<td>1.22308e+07 ns [1.21483e+07, 1.23022e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;validation&#95;2d/toroidal&#95;small/128</td>
<td>4.01619e+06 ns [3.99843e+06, 4.02897e+06] (0.95 confidence)</td>
</tr>
</tbody>
</table>
