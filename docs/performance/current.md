<!-- research-repo-tools/run-report/v4 -->
# CDT release-signal timings

Run: `ee9641e993073a8313a4ab0622e1d23a65ff576549124e4739815c317e31275c`

Evidence: [run payload](runs/runs/ee9641e993073a8313a4ab0622e1d23a65ff576549124e4739815c317e31275c/run.json) ·
[evidence envelope](runs/runs/ee9641e993073a8313a4ab0622e1d23a65ff576549124e4739815c317e31275c/evidence.json).

Initial baseline for benchmark series `cdt-release-signal`. Timings include uncertainty intervals. The revision identifies the base commit and the source
SHA-256 identifies the measured working-tree snapshot.

## cdt

Semantic contract: cdt-2d-release-signal-v1. Collection session: `be1ea429d05f4b538793daa43bda9df4`.
Collection interval (Unix ns): 1795900086323523000–1795900389956763000.
Acquisition: newly collected.

- current: available — inside declared release interval; release v0.2.0; revision `ce3756b4e98378f542e087cf767cf231f71b4203`.
  Source SHA-256: `89304ecf1d7af0f8f668a56db9fffa3f0db2816d06bf43c73998e17baed602c4`; harness SHA-256:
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
<td>3.21529e+07 ns [3.21164e+07, 3.2189e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;generation&#95;2d/open&#95;strip&#95;medium/200</td>
<td>1.83137e+07 ns [1.82908e+07, 1.8336e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;generation&#95;2d/open&#95;strip&#95;small/96</td>
<td>7.98275e+06 ns [7.9752e+06, 7.9921e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;generation&#95;2d/toroidal&#95;medium/120</td>
<td>1.54955e+08 ns [1.54584e+08, 1.55329e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;generation&#95;2d/toroidal&#95;small/64</td>
<td>5.81322e+07 ns [5.80917e+07, 5.81805e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;local&#95;finalization&#95;by&#95;slices&#95;2d/16</td>
<td>2.96711e+06 ns [2.96219e+06, 2.97226e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;local&#95;finalization&#95;by&#95;slices&#95;2d/32</td>
<td>3.01633e+06 ns [3.00796e+06, 3.02481e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;local&#95;finalization&#95;by&#95;slices&#95;2d/64</td>
<td>3.15112e+06 ns [3.14497e+06, 3.15696e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;local&#95;finalization&#95;by&#95;slices&#95;2d/8</td>
<td>2.9882e+06 ns [2.97996e+06, 2.99702e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;metropolis&#95;2d/open&#95;strip&#95;small/30</td>
<td>2.21181e+08 ns [2.20963e+08, 2.21379e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;metropolis&#95;2d/open&#95;strip&#95;tiny/12</td>
<td>2.55447e+07 ns [2.54897e+07, 2.56008e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;move&#95;attempts&#95;2d/EdgeFlip/342</td>
<td>2.50418e+06 ns [2.50007e+06, 2.50865e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;move&#95;attempts&#95;2d/Move13Add/240</td>
<td>1.68473e+06 ns [1.68036e+06, 1.68977e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;move&#95;attempts&#95;2d/Move22/342</td>
<td>2.49697e+06 ns [2.49314e+06, 2.50131e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;move&#95;attempts&#95;2d/Move31Remove/242</td>
<td>1.40375e+06 ns [1.40244e+06, 1.40514e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/cold&#95;view/open&#95;strip&#95;medium</td>
<td>2.00209e+06 ns [1.9994e+06, 2.00505e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/cold&#95;view/toroidal&#95;medium</td>
<td>1.65551e+06 ns [1.64159e+06, 1.67079e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/cold&#95;view/toroidal&#95;probe</td>
<td>1.05463e+07 ns [1.05193e+07, 1.05739e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/commit&#95;32&#95;attempts/open&#95;strip&#95;medium</td>
<td>1.05708e+08 ns [1.05564e+08, 1.05869e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/commit&#95;32&#95;attempts/toroidal&#95;medium</td>
<td>1.04742e+08 ns [1.04501e+08, 1.0502e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/commit&#95;32&#95;attempts/toroidal&#95;probe</td>
<td>5.57899e+08 ns [5.56308e+08, 5.59567e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/discard&#95;32&#95;attempts/open&#95;strip&#95;medium</td>
<td>1.05286e+08 ns [1.05204e+08, 1.05383e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/discard&#95;32&#95;attempts/toroidal&#95;medium</td>
<td>1.04208e+08 ns [1.03785e+08, 1.04671e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/discard&#95;32&#95;attempts/toroidal&#95;probe</td>
<td>5.59896e+08 ns [5.57946e+08, 5.61955e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/warm&#95;view/open&#95;strip&#95;medium</td>
<td>1.23754 ns [1.23719, 1.23813] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/warm&#95;view/toroidal&#95;medium</td>
<td>1.23763 ns [1.23723, 1.2383] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/warm&#95;view/toroidal&#95;probe</td>
<td>1.23765 ns [1.2372, 1.23828] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/open&#95;strip&#95;medium&#95;EdgeFlip/342</td>
<td>2.51198e+06 ns [2.51036e+06, 2.51369e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/open&#95;strip&#95;medium&#95;Move13Add/342</td>
<td>1.34149e+06 ns [1.34013e+06, 1.34333e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/open&#95;strip&#95;medium&#95;Move22/342</td>
<td>2.51403e+06 ns [2.50756e+06, 2.52052e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/open&#95;strip&#95;medium&#95;Move31Remove/342</td>
<td>51627.9 ns [51457.1, 51818.8] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/toroidal&#95;medium&#95;EdgeFlip/240</td>
<td>2.36468e+06 ns [2.36076e+06, 2.36819e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/toroidal&#95;medium&#95;Move13Add/240</td>
<td>1.67216e+06 ns [1.66942e+06, 1.67526e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/toroidal&#95;medium&#95;Move22/240</td>
<td>2.36407e+06 ns [2.35971e+06, 2.36864e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/toroidal&#95;medium&#95;Move31Remove/240</td>
<td>1.43189e+06 ns [1.42987e+06, 1.43385e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/toroidal&#95;probe&#95;EdgeFlip/1024</td>
<td>1.35528e+07 ns [1.35227e+07, 1.35874e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/toroidal&#95;probe&#95;Move13Add/1024</td>
<td>6.94415e+06 ns [6.91881e+06, 6.97023e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/toroidal&#95;probe&#95;Move22/1024</td>
<td>1.34554e+07 ns [1.3435e+07, 1.34803e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/toroidal&#95;probe&#95;Move31Remove/1024</td>
<td>5.88252e+06 ns [5.86475e+06, 5.90205e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;random&#95;move&#95;attempt&#95;budget&#95;2d/open&#95;strip&#95;small/30</td>
<td>1.23418e+08 ns [1.22903e+08, 1.24202e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;random&#95;move&#95;attempt&#95;budget&#95;2d/open&#95;strip&#95;tiny/12</td>
<td>3.84336e+07 ns [3.82846e+07, 3.86093e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;random&#95;move&#95;attempt&#95;budget&#95;2d/toroidal&#95;tiny/24</td>
<td>1.28014e+08 ns [1.2759e+08, 1.28693e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;single&#95;metropolis&#95;proposal&#95;2d/open&#95;strip&#95;medium/342</td>
<td>2.31287e+07 ns [2.30811e+07, 2.31782e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;single&#95;metropolis&#95;proposal&#95;2d/toroidal&#95;medium/240</td>
<td>2.91839e+07 ns [2.90561e+07, 2.9316e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;single&#95;metropolis&#95;proposal&#95;2d/toroidal&#95;probe/1024</td>
<td>4.00281e+08 ns [3.97316e+08, 4.03432e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;state&#95;dependent&#95;policy&#95;2d/single&#95;metropolis&#95;proposal</td>
<td>2.74869e+07 ns [2.74563e+07, 2.75202e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;successful&#95;local&#95;finalization&#95;2d/toroidal&#95;large/386</td>
<td>2.26667e+06 ns [2.26169e+06, 2.2719e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;successful&#95;local&#95;finalization&#95;2d/toroidal&#95;medium/242</td>
<td>1.3998e+06 ns [1.39808e+06, 1.40184e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;successful&#95;local&#95;finalization&#95;2d/toroidal&#95;small/130</td>
<td>781264 ns [780745, 782089] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;validation&#95;2d/open&#95;strip&#95;large/594</td>
<td>1.58274e+07 ns [1.58083e+07, 1.58467e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;validation&#95;2d/open&#95;strip&#95;medium/342</td>
<td>9.05029e+06 ns [9.03046e+06, 9.06929e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;validation&#95;2d/open&#95;strip&#95;small/154</td>
<td>3.93247e+06 ns [3.92774e+06, 3.93811e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;validation&#95;2d/toroidal&#95;medium/240</td>
<td>1.2255e+07 ns [1.22208e+07, 1.22925e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;validation&#95;2d/toroidal&#95;small/128</td>
<td>3.9284e+06 ns [3.89553e+06, 3.9627e+06] (0.95 confidence)</td>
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
<td>3.21637e+07 ns [3.20886e+07, 3.22009e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;generation&#95;2d/open&#95;strip&#95;medium/200</td>
<td>1.83155e+07 ns [1.82913e+07, 1.83377e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;generation&#95;2d/open&#95;strip&#95;small/96</td>
<td>7.97923e+06 ns [7.97265e+06, 7.98822e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;generation&#95;2d/toroidal&#95;medium/120</td>
<td>1.5492e+08 ns [1.54349e+08, 1.55498e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;generation&#95;2d/toroidal&#95;small/64</td>
<td>5.81052e+07 ns [5.80761e+07, 5.81758e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;local&#95;finalization&#95;by&#95;slices&#95;2d/16</td>
<td>2.96476e+06 ns [2.96e+06, 2.97476e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;local&#95;finalization&#95;by&#95;slices&#95;2d/32</td>
<td>3.01567e+06 ns [3.00608e+06, 3.02806e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;local&#95;finalization&#95;by&#95;slices&#95;2d/64</td>
<td>3.15284e+06 ns [3.14226e+06, 3.15894e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;local&#95;finalization&#95;by&#95;slices&#95;2d/8</td>
<td>2.98648e+06 ns [2.97529e+06, 3.00093e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;metropolis&#95;2d/open&#95;strip&#95;small/30</td>
<td>2.21214e+08 ns [2.20924e+08, 2.21432e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;metropolis&#95;2d/open&#95;strip&#95;tiny/12</td>
<td>2.55397e+07 ns [2.54404e+07, 2.56332e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;move&#95;attempts&#95;2d/EdgeFlip/342</td>
<td>2.50171e+06 ns [2.49769e+06, 2.51172e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;move&#95;attempts&#95;2d/Move13Add/240</td>
<td>1.68109e+06 ns [1.67799e+06, 1.69138e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;move&#95;attempts&#95;2d/Move22/342</td>
<td>2.49386e+06 ns [2.49153e+06, 2.50244e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;move&#95;attempts&#95;2d/Move31Remove/242</td>
<td>1.40345e+06 ns [1.40232e+06, 1.40537e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/cold&#95;view/open&#95;strip&#95;medium</td>
<td>2.00203e+06 ns [2.00021e+06, 2.00347e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/cold&#95;view/toroidal&#95;medium</td>
<td>1.64761e+06 ns [1.63438e+06, 1.67679e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/cold&#95;view/toroidal&#95;probe</td>
<td>1.05512e+07 ns [1.05132e+07, 1.05676e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/commit&#95;32&#95;attempts/open&#95;strip&#95;medium</td>
<td>1.05635e+08 ns [1.05559e+08, 1.05876e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/commit&#95;32&#95;attempts/toroidal&#95;medium</td>
<td>1.04634e+08 ns [1.04425e+08, 1.0501e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/commit&#95;32&#95;attempts/toroidal&#95;probe</td>
<td>5.57783e+08 ns [5.55294e+08, 5.60385e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/discard&#95;32&#95;attempts/open&#95;strip&#95;medium</td>
<td>1.05265e+08 ns [1.05178e+08, 1.0534e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/discard&#95;32&#95;attempts/toroidal&#95;medium</td>
<td>1.04338e+08 ns [1.03554e+08, 1.0457e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/discard&#95;32&#95;attempts/toroidal&#95;probe</td>
<td>5.5891e+08 ns [5.56963e+08, 5.63586e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/warm&#95;view/open&#95;strip&#95;medium</td>
<td>1.23725 ns [1.23713, 1.2375] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/warm&#95;view/toroidal&#95;medium</td>
<td>1.23736 ns [1.23714, 1.23758] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;persistent&#95;proposals&#95;2d/warm&#95;view/toroidal&#95;probe</td>
<td>1.23727 ns [1.23713, 1.23791] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/open&#95;strip&#95;medium&#95;EdgeFlip/342</td>
<td>2.51219e+06 ns [2.50923e+06, 2.51447e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/open&#95;strip&#95;medium&#95;Move13Add/342</td>
<td>1.34086e+06 ns [1.33986e+06, 1.34214e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/open&#95;strip&#95;medium&#95;Move22/342</td>
<td>2.51334e+06 ns [2.50386e+06, 2.52423e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/open&#95;strip&#95;medium&#95;Move31Remove/342</td>
<td>51536.7 ns [51399.2, 51861.9] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/toroidal&#95;medium&#95;EdgeFlip/240</td>
<td>2.36669e+06 ns [2.36014e+06, 2.36942e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/toroidal&#95;medium&#95;Move13Add/240</td>
<td>1.67013e+06 ns [1.66849e+06, 1.67658e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/toroidal&#95;medium&#95;Move22/240</td>
<td>2.36151e+06 ns [2.35707e+06, 2.37096e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/toroidal&#95;medium&#95;Move31Remove/240</td>
<td>1.43155e+06 ns [1.42952e+06, 1.43459e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/toroidal&#95;probe&#95;EdgeFlip/1024</td>
<td>1.35452e+07 ns [1.35119e+07, 1.35871e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/toroidal&#95;probe&#95;Move13Add/1024</td>
<td>6.93502e+06 ns [6.90112e+06, 6.99238e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/toroidal&#95;probe&#95;Move22/1024</td>
<td>1.345e+07 ns [1.34327e+07, 1.34665e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;proposal&#95;site&#95;move&#95;attempts&#95;2d/toroidal&#95;probe&#95;Move31Remove/1024</td>
<td>5.87145e+06 ns [5.85483e+06, 5.90795e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;random&#95;move&#95;attempt&#95;budget&#95;2d/open&#95;strip&#95;small/30</td>
<td>1.2319e+08 ns [1.22736e+08, 1.23437e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;random&#95;move&#95;attempt&#95;budget&#95;2d/open&#95;strip&#95;tiny/12</td>
<td>3.84282e+07 ns [3.81644e+07, 3.85444e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;random&#95;move&#95;attempt&#95;budget&#95;2d/toroidal&#95;tiny/24</td>
<td>1.27629e+08 ns [1.27504e+08, 1.2804e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;single&#95;metropolis&#95;proposal&#95;2d/open&#95;strip&#95;medium/342</td>
<td>2.31122e+07 ns [2.30644e+07, 2.32e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;single&#95;metropolis&#95;proposal&#95;2d/toroidal&#95;medium/240</td>
<td>2.91706e+07 ns [2.89838e+07, 2.93739e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;single&#95;metropolis&#95;proposal&#95;2d/toroidal&#95;probe/1024</td>
<td>3.99315e+08 ns [3.96262e+08, 4.04667e+08] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;state&#95;dependent&#95;policy&#95;2d/single&#95;metropolis&#95;proposal</td>
<td>2.74786e+07 ns [2.74416e+07, 2.75304e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;successful&#95;local&#95;finalization&#95;2d/toroidal&#95;large/386</td>
<td>2.26454e+06 ns [2.26015e+06, 2.2771e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;successful&#95;local&#95;finalization&#95;2d/toroidal&#95;medium/242</td>
<td>1.39869e+06 ns [1.39762e+06, 1.40221e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;successful&#95;local&#95;finalization&#95;2d/toroidal&#95;small/130</td>
<td>780908 ns [780673, 781226] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;validation&#95;2d/open&#95;strip&#95;large/594</td>
<td>1.58297e+07 ns [1.58025e+07, 1.58525e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;validation&#95;2d/open&#95;strip&#95;medium/342</td>
<td>9.05485e+06 ns [9.01547e+06, 9.08269e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;validation&#95;2d/open&#95;strip&#95;small/154</td>
<td>3.93274e+06 ns [3.92551e+06, 3.9365e+06] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;validation&#95;2d/toroidal&#95;medium/240</td>
<td>1.22325e+07 ns [1.22057e+07, 1.23125e+07] (0.95 confidence)</td>
</tr>
<tr>
<td>cdt&#95;validation&#95;2d/toroidal&#95;small/128</td>
<td>3.91701e+06 ns [3.86958e+06, 3.99193e+06] (0.95 confidence)</td>
</tr>
</tbody>
</table>
