# Dependencies

Every other package that reaches your machine with figtrim 0.1.0: all levels, run-time and build-time, default features, 64-bit Linux.
Both counted in the same way on 1 January 2027:

| | packages besides itself |
|---|---:|
| figtrim 0.1.0 | 0 |
| dtoa-short 0.4.0 | 1 |

figtrim has none: the conversion from a float to its shortest digits, which dtoa-short takes from `dtoa`, is written
here, without `unsafe`.

An exact pin (`"=0.1.0"`) means that no later version reaches you before you choose it.
