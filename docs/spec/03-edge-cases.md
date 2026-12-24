# dtoa-short 0.4.0: edge cases (175 rows)

Every row was produced in the spec author's scratch lab by calling dtoa-short 0.4.0 and was
cross-checked against the model of `02-output-format.md` section 5 (identical text and
`Notation` on every finite row). Inputs are given as the decimal literal that was parsed with
Rust's `str::parse` for the stated type and as the resulting bit pattern; when two literals
name the same bit pattern, the note says so. "Notation" is `dp` = `decimal_point`,
`sci` = `scientific` (1 = true). The output column is the exact text written, without the
backticks. Finite rows were written with `dtoa_short::write`; `Floating::write` and
`write_unchecked` give the same text and `Notation` for finite input.

### f64 (15 significant digits)

| # | input literal | bits (hex) | output | Notation | note |
|---|---|---|---|---|---|
| 1 | `0.0` | `0x0000000000000000` | `0` | dp=0 sci=0 | zero |
| 2 | `-0.0` | `0x8000000000000000` | `0` | dp=0 sci=0 | negative zero loses its sign |
| 3 | `1.0` | `0x3ff0000000000000` | `1` | dp=0 sci=0 | integer, no point |
| 4 | `-1.0` | `0xbff0000000000000` | `-1` | dp=0 sci=0 | negative integer |
| 5 | `2.5` | `0x4004000000000000` | `2.5` | dp=1 sci=0 |  |
| 6 | `-2.5` | `0xc004000000000000` | `-2.5` | dp=1 sci=0 |  |
| 7 | `0.5` | `0x3fe0000000000000` | `0.5` | dp=1 sci=0 |  |
| 8 | `0.1` | `0x3fb999999999999a` | `0.1` | dp=1 sci=0 |  |
| 9 | `0.3` | `0x3fd3333333333333` | `0.3` | dp=1 sci=0 |  |
| 10 | `0.30000000000000004` | `0x3fd3333333333334` | `0.3` | dp=1 sci=0 | 0.1+0.2: 17 digits round to 15 |
| 11 | `0.3333333333333333` | `0x3fd5555555555555` | `0.333333333333333` | dp=1 sci=0 | 1/3 |
| 12 | `0.6666666666666666` | `0x3fe5555555555555` | `0.666666666666667` | dp=1 sci=0 | 2/3 rounds up |
| 13 | `123.456` | `0x405edd2f1a9fbe77` | `123.456` | dp=1 sci=0 |  |
| 14 | `-123.456` | `0xc05edd2f1a9fbe77` | `-123.456` | dp=1 sci=0 |  |
| 15 | `10.0` | `0x4024000000000000` | `10` | dp=0 sci=0 |  |
| 16 | `100.0` | `0x4059000000000000` | `100` | dp=0 sci=0 |  |
| 17 | `1e15` | `0x430c6bf526340000` | `1000000000000000` | dp=0 sci=0 |  |
| 18 | `1e16` | `0x4341c37937e08000` | `10000000000000000` | dp=0 sci=0 |  |
| 19 | `1e17` | `0x4376345785d8a000` | `100000000000000000` | dp=0 sci=0 |  |
| 20 | `1e20` | `0x4415af1d78b58c40` | `100000000000000000000` | dp=0 sci=0 | last power of ten printed plain |
| 21 | `1e21` | `0x444b1ae4d6e2ef50` | `1e21` | dp=0 sci=1 | first power of ten printed in E-notation |
| 22 | `-1e21` | `0xc44b1ae4d6e2ef50` | `-1e21` | dp=0 sci=1 |  |
| 23 | `1e22` | `0x4480f0cf064dd592` | `1e22` | dp=0 sci=1 |  |
| 24 | `123456789012345.0` | `0x42dc12218377de40` | `123456789012345` | dp=0 sci=0 | 15 digits kept |
| 25 | `1234567890123456.0` | `0x43118b54f22aeb00` | `1234567890123460` | dp=0 sci=0 | 16 digits: last digit rounded, zero-filled |
| 26 | `1234567890123455.0` | `0x43118b54f22aeafc` | `1234567890123460` | dp=0 sci=0 | 16 digits ending in 5 |
| 27 | `123456789012345678.0` | `0x437b69b4ba630f35` | `123456789012346000` | dp=0 sci=0 | zero-filled, still plain |
| 28 | `9007199254740992.0` | `0x4340000000000000` | `9007199254740990` | dp=0 sci=0 | 2^53 |
| 29 | `9007199254740993.0` | `0x4340000000000000` | `9007199254740990` | dp=0 sci=0 | 2^53+1 is not representable |
| 30 | `9223372036854775808.0` | `0x43e0000000000000` | `9223372036854780000` | dp=0 sci=0 | 2^63 |
| 31 | `18446744073709551616.0` | `0x43f0000000000000` | `18446744073709600000` | dp=0 sci=0 | 2^64 |
| 32 | `999999999999999.4` | `0x430c6bf52633fffb` | `999999999999999` | dp=0 sci=0 | rounds down |
| 33 | `999999999999999.6` | `0x430c6bf52633fffd` | `1000000000000000` | dp=0 sci=0 | carry adds an integer digit |
| 34 | `999999999999999.5` | `0x430c6bf52633fffc` | `1000000000000000` | dp=0 sci=0 |  |
| 35 | `99999999999999990000.0` | `0x4415af1d78b58c3f` | `100000000000000000000` | dp=0 sci=0 | carry, plain |
| 36 | `999999999999999900000.0` | `0x444b1ae4d6e2ef4f` | `1000000000000000000000` | dp=0 sci=0 | largest below 1e21: carry to 22 digits, still plain |
| 37 | `999999999999999000000.0` | `0x444b1ae4d6e2ef48` | `999999999999999000000` | dp=0 sci=0 | no carry |
| 38 | `1e-1` | `0x3fb999999999999a` | `0.1` | dp=1 sci=0 |  |
| 39 | `1e-2` | `0x3f847ae147ae147b` | `0.01` | dp=1 sci=0 |  |
| 40 | `1e-5` | `0x3ee4f8b588e368f1` | `0.00001` | dp=1 sci=0 |  |
| 41 | `1e-6` | `0x3eb0c6f7a0b5ed8d` | `0.000001` | dp=1 sci=0 | smallest power of ten printed plain |
| 42 | `1e-7` | `0x3e7ad7f29abcaf48` | `1e-7` | dp=0 sci=1 | largest negative power printed in E-notation |
| 43 | `-1e-7` | `0xbe7ad7f29abcaf48` | `-1e-7` | dp=0 sci=1 |  |
| 44 | `0.0000012345` | `0x3eb4b6231abfd271` | `0.0000012345` | dp=1 sci=0 |  |
| 45 | `0.00000012345` | `0x3e8091b5aeffdb8e` | `1.2345e-7` | dp=1 sci=1 |  |
| 46 | `0.000001000000000000001` | `0x3eb0c6f7a0b5ed92` | `0.000001` | dp=1 sci=0 | rounds to 1e-6 |
| 47 | `9.99999999999999e-7` | `0x3eb0c6f7a0b5ed88` | `9.99999999999999e-7` | dp=1 sci=1 | 15 nines, no carry |
| 48 | `9.999999999999995e-7` | `0x3eb0c6f7a0b5ed8b` | `10e-7` | dp=0 sci=1 | carry inside E-notation gives 10e-7 |
| 49 | `9.999999999999999e-7` | `0x3eb0c6f7a0b5ed8d` | `0.000001` | dp=1 sci=0 | this literal is the same double as `1e-6`; its dtoa digits are `0.000001`, so plain |
| 50 | `-9.999999999999999e-7` | `0xbeb0c6f7a0b5ed8d` | `-0.000001` | dp=1 sci=0 | same double as `-1e-6` |
| 51 | `1.000000000000005` | `0x3ff0000000000017` | `1.00000000000001` | dp=1 sci=0 | dtoa digits `1.000000000000005`: digit 16 is 5, rounds up |
| 52 | `1.0000000000000049` | `0x3ff0000000000016` | `1` | dp=0 sci=0 |  |
| 53 | `1.000000000000015` | `0x3ff0000000000044` | `1.00000000000002` | dp=1 sci=0 |  |
| 54 | `1.000000000000025` | `0x3ff0000000000071` | `1.00000000000003` | dp=1 sci=0 |  |
| 55 | `0.9999999999999994` | `0x3feffffffffffffb` | `1` | dp=0 sci=0 | Grisu2 digits ...995 round up to 1 |
| 56 | `0.9999999999999996` | `0x3feffffffffffffc` | `1` | dp=0 sci=0 |  |
| 57 | `1.2345678901234567e-200` | `0x166e3d71f622be94` | `1.23456789012346e-200` | dp=1 sci=1 |  |
| 58 | `1.5e300` | `0x7e41eb2d66005835` | `1.5e300` | dp=1 sci=1 |  |
| 59 | `1e300` | `0x7e37e43c8800759c` | `1e300` | dp=0 sci=1 |  |
| 60 | `1e308` | `0x7fe1ccf385ebc8a0` | `1e308` | dp=0 sci=1 |  |
| 61 | `1e-300` | `0x01a56e1fc2f8f359` | `1e-300` | dp=0 sci=1 |  |
| 62 | `2.5e-10` | `0x3df12e0be826d695` | `2.5e-10` | dp=1 sci=1 |  |
| 63 | `-2.5e-10` | `0xbdf12e0be826d695` | `-2.5e-10` | dp=1 sci=1 |  |
| 64 | `1.7976931348623157e308` | `0x7fefffffffffffff` | `1.79769313486232e308` | dp=1 sci=1 | f64::MAX |
| 65 | `-1.7976931348623157e308` | `0xffefffffffffffff` | `-1.79769313486232e308` | dp=1 sci=1 | f64::MIN |
| 66 | `2.2250738585072014e-308` | `0x0010000000000000` | `2.2250738585072e-308` | dp=1 sci=1 | MIN_POSITIVE |
| 67 | `2.225073858507201e-308` | `0x000fffffffffffff` | `2.2250738585072e-308` | dp=1 sci=1 | largest subnormal |
| 68 | `5e-324` | `0x0000000000000001` | `5e-324` | dp=0 sci=1 | smallest subnormal |
| 69 | `-5e-324` | `0x8000000000000001` | `-5e-324` | dp=0 sci=1 |  |
| 70 | `1e-323` | `0x0000000000000002` | `1e-323` | dp=0 sci=1 |  |
| 71 | `4.9406564584124654e-322` | `0x0000000000000064` | `4.94e-322` | dp=1 sci=1 |  |
| 72 | `2.220446049250313e-16` | `0x3cb0000000000000` | `2.22044604925031e-16` | dp=1 sci=1 | EPSILON |
| 73 | `3.141592653589793` | `0x400921fb54442d18` | `3.14159265358979` | dp=1 sci=0 | pi |
| 74 | `2.718281828459045` | `0x4005bf0a8b145769` | `2.71828182845905` | dp=1 sci=0 | e |
| 75 | `1.4142135623730951` | `0x3ff6a09e667f3bcd` | `1.4142135623731` | dp=1 sci=0 | sqrt 2 |
| 76 | `0.1234567890123456` | `0x3fbf9add3746f659` | `0.123456789012346` | dp=1 sci=0 |  |
| 77 | `12345678.9` | `0x41678c29dccccccd` | `12345678.9` | dp=1 sci=0 |  |
| 78 | `0.000123456` | `0x3f202e7ef70994dd` | `0.000123456` | dp=1 sci=0 |  |
| 79 | `33.333333333333336` | `0x4040aaaaaaaaaaab` | `33.3333333333333` | dp=1 sci=0 | 100/3 |
| 80 | `66.66666666666667` | `0x4050aaaaaaaaaaab` | `66.6666666666667` | dp=1 sci=0 | 200/3 |
| 81 | `14.285714285714286` | `0x402c924924924925` | `14.2857142857143` | dp=1 sci=0 | 100/7 |
| 82 | `-0.14285714285714285` | `0xbfc2492492492492` | `-0.142857142857143` | dp=1 sci=0 | -1/7 |
| 83 | `1e100` | `0x54b249ad2594c37d` | `1e100` | dp=0 sci=1 |  |
| 84 | `1.5e-100` | `0x2b34ff632b6a83e4` | `1.5e-100` | dp=1 sci=1 |  |

### f32 (6 significant digits)

| # | input literal | bits (hex) | output | Notation | note |
|---|---|---|---|---|---|
| 85 | `0.0` | `0x00000000` | `0` | dp=0 sci=0 | zero |
| 86 | `-0.0` | `0x80000000` | `0` | dp=0 sci=0 | negative zero loses its sign |
| 87 | `1.0` | `0x3f800000` | `1` | dp=0 sci=0 |  |
| 88 | `-1.0` | `0xbf800000` | `-1` | dp=0 sci=0 |  |
| 89 | `0.5` | `0x3f000000` | `0.5` | dp=1 sci=0 |  |
| 90 | `0.1` | `0x3dcccccd` | `0.1` | dp=1 sci=0 |  |
| 91 | `0.2` | `0x3e4ccccd` | `0.2` | dp=1 sci=0 |  |
| 92 | `0.3` | `0x3e99999a` | `0.3` | dp=1 sci=0 |  |
| 93 | `1.5` | `0x3fc00000` | `1.5` | dp=1 sci=0 |  |
| 94 | `2.5` | `0x40200000` | `2.5` | dp=1 sci=0 |  |
| 95 | `12.5` | `0x41480000` | `12.5` | dp=1 sci=0 |  |
| 96 | `0.33333334` | `0x3eaaaaab` | `0.333333` | dp=1 sci=0 | 1/3: 6 digits |
| 97 | `0.6666667` | `0x3f2aaaab` | `0.666667` | dp=1 sci=0 | 2/3 |
| 98 | `33.333332` | `0x42055555` | `33.3333` | dp=1 sci=0 | 100/3 |
| 99 | `66.66667` | `0x42855556` | `66.6667` | dp=1 sci=0 | 200/3 |
| 100 | `14.285714` | `0x41649249` | `14.2857` | dp=1 sci=0 | 100/7 |
| 101 | `0.14285715` | `0x3e124925` | `0.142857` | dp=1 sci=0 |  |
| 102 | `123456.0` | `0x47f12000` | `123456` | dp=0 sci=0 | 6 digits |
| 103 | `1234567.0` | `0x4996b438` | `1234570` | dp=0 sci=0 | 7th digit rounds, zero-filled |
| 104 | `1234565.0` | `0x4996b428` | `1234570` | dp=0 sci=0 | 7th digit 5 |
| 105 | `1234564.0` | `0x4996b420` | `1234560` | dp=0 sci=0 |  |
| 106 | `16777216.0` | `0x4b800000` | `16777200` | dp=0 sci=0 | 2^24 |
| 107 | `16777217.0` | `0x4b800000` | `16777200` | dp=0 sci=0 | 2^24+1 is not representable |
| 108 | `123456789.0` | `0x4ceb79a3` | `123457000` | dp=0 sci=0 |  |
| 109 | `37346050.0` | `0x4c0e76c0` | `37346000` | dp=0 sci=0 | Grisu2 digits round down |
| 110 | `999999.5` | `0x497423f8` | `1000000` | dp=0 sci=0 | carry gives 1000000 |
| 111 | `999999.4` | `0x497423f6` | `999999` | dp=0 sci=0 |  |
| 112 | `9999995.0` | `0x4b18967b` | `10000000` | dp=0 sci=0 | carry adds a digit |
| 113 | `9999994.0` | `0x4b18967a` | `9999990` | dp=0 sci=0 |  |
| 114 | `0.9999995` | `0x3f7ffff8` | `1` | dp=0 sci=0 | rounds to 1, no point |
| 115 | `0.99999946` | `0x3f7ffff7` | `0.999999` | dp=1 sci=0 |  |
| 116 | `1.0000005` | `0x3f800004` | `1` | dp=0 sci=0 |  |
| 117 | `1.0000015` | `0x3f80000d` | `1` | dp=0 sci=0 |  |
| 118 | `1.000005` | `0x3f80002a` | `1.00001` | dp=1 sci=0 | 7th digit 5 |
| 119 | `1.000015` | `0x3f80007e` | `1.00002` | dp=1 sci=0 |  |
| 120 | `1.000025` | `0x3f8000d2` | `1.00003` | dp=1 sci=0 |  |
| 121 | `12345.65` | `0x4640e69a` | `12345.7` | dp=1 sci=0 | tie on the 7th digit |
| 122 | `12345.75` | `0x4640e700` | `12345.8` | dp=1 sci=0 |  |
| 123 | `1.2345655` | `0x3f9e063e` | `1.23457` | dp=1 sci=0 |  |
| 124 | `0.12345675` | `0x3dfcd6e4` | `0.123457` | dp=1 sci=0 |  |
| 125 | `1e5` | `0x47c35000` | `100000` | dp=0 sci=0 |  |
| 126 | `1e6` | `0x49742400` | `1000000` | dp=0 sci=0 |  |
| 127 | `1e7` | `0x4b189680` | `10000000` | dp=0 sci=0 |  |
| 128 | `1e10` | `0x501502f9` | `10000000000` | dp=0 sci=0 |  |
| 129 | `1e15` | `0x58635fa9` | `1000000000000000` | dp=0 sci=0 |  |
| 130 | `1e20` | `0x60ad78ec` | `100000000000000000000` | dp=0 sci=0 |  |
| 131 | `1e21` | `0x6258d727` | `1e21` | dp=0 sci=1 | first power of ten in E-notation |
| 132 | `9.999999e20` | `0x6258d725` | `1000000000000000000000` | dp=0 sci=0 | carry, plain 22 digits |
| 133 | `9.99999e20` | `0x6258d719` | `999999000000000000000` | dp=0 sci=0 |  |
| 134 | `1e22` | `0x64078678` | `1e22` | dp=0 sci=1 |  |
| 135 | `1e30` | `0x7149f2ca` | `1e30` | dp=0 sci=1 |  |
| 136 | `1e-5` | `0x3727c5ac` | `0.00001` | dp=1 sci=0 |  |
| 137 | `1e-6` | `0x358637bd` | `0.000001` | dp=1 sci=0 | plain |
| 138 | `1e-7` | `0x33d6bf95` | `1e-7` | dp=0 sci=1 | E-notation |
| 139 | `-1e-7` | `0xb3d6bf95` | `-1e-7` | dp=0 sci=1 |  |
| 140 | `9.999999e-7` | `0x358637bc` | `10e-7` | dp=0 sci=1 | carry inside E-notation gives 10e-7 |
| 141 | `9.999995e-7` | `0x358637b9` | `10e-7` | dp=0 sci=1 |  |
| 142 | `9.999994e-7` | `0x358637b8` | `9.99999e-7` | dp=1 sci=1 | no carry |
| 143 | `-9.999999e-7` | `0xb58637bc` | `-10e-7` | dp=0 sci=1 |  |
| 144 | `1.5e-7` | `0x34210fb0` | `1.5e-7` | dp=1 sci=1 |  |
| 145 | `2.929875e-15` | `0x27531ea7` | `2.92987e-15` | dp=1 sci=1 | Grisu2 digits round down |
| 146 | `3.4028235e38` | `0x7f7fffff` | `3.40282e38` | dp=1 sci=1 | f32::MAX |
| 147 | `-3.4028235e38` | `0xff7fffff` | `-3.40282e38` | dp=1 sci=1 | f32::MIN |
| 148 | `1.1754944e-38` | `0x00800000` | `1.17549e-38` | dp=1 sci=1 | MIN_POSITIVE |
| 149 | `1.1754942e-38` | `0x007fffff` | `1.17549e-38` | dp=1 sci=1 | largest subnormal |
| 150 | `1e-45` | `0x00000001` | `1e-45` | dp=0 sci=1 | smallest subnormal |
| 151 | `-1e-45` | `0x80000001` | `-1e-45` | dp=0 sci=1 |  |
| 152 | `3e-45` | `0x00000002` | `3e-45` | dp=0 sci=1 |  |
| 153 | `1.1920929e-7` | `0x34000000` | `1.19209e-7` | dp=1 sci=1 | EPSILON |
| 154 | `3.1415927` | `0x40490fdb` | `3.14159` | dp=1 sci=0 | pi |
| 155 | `2.7182817` | `0x402df854` | `2.71828` | dp=1 sci=0 | e |
| 156 | `0.001` | `0x3a83126f` | `0.001` | dp=1 sci=0 |  |
| 157 | `0.0001234` | `0x390164ef` | `0.0001234` | dp=1 sci=0 |  |
| 158 | `100.0` | `0x42c80000` | `100` | dp=0 sci=0 |  |
| 159 | `65535.0` | `0x477fff00` | `65535` | dp=0 sci=0 |  |
| 160 | `0.017453292` | `0x3c8efa35` | `0.0174533` | dp=1 sci=0 | pi/180 |
| 161 | `57.29578` | `0x42652ee1` | `57.2958` | dp=1 sci=0 | 180/pi |

### Non-finite inputs

| # | input | bits (hex) | `write` / `Floating::write` | written | `write_unchecked` output (unspecified) | its Notation |
|---|---|---|---|---|---|---|
| 162 | `f64::NAN` | `0x7ff8000000000000` | `Err(NonFinite)` | `""` | `2.69653970229347e308` | dp=1 sci=1 |
| 163 | `-f64::NAN` | `0xfff8000000000000` | `Err(NonFinite)` | `""` | `2.69653970229347e308` | dp=1 sci=1 |
| 164 | `f64::INFINITY` | `0x7ff0000000000000` | `Err(NonFinite)` | `""` | `1.79769313486232e308` | dp=1 sci=1 |
| 165 | `f64::NEG_INFINITY` | `0xfff0000000000000` | `Err(NonFinite)` | `""` | `-1.79769313486232e308` | dp=1 sci=1 |
| 166 | `NaN payload 1` | `0x7ff0000000000001` | `Err(NonFinite)` | `""` | `1.79769313486232e308` | dp=1 sci=1 |
| 167 | `NaN all ones` | `0x7fffffffffffffff` | `Err(NonFinite)` | `""` | `3.59538626972463e308` | dp=1 sci=1 |
| 168 | `f32::NAN` | `0x7fc00000` | `Err(NonFinite)` | `""` | `5.10424e38` | dp=1 sci=1 |
| 169 | `-f32::NAN` | `0xffc00000` | `Err(NonFinite)` | `""` | `5.10424e38` | dp=1 sci=1 |
| 170 | `f32::INFINITY` | `0x7f800000` | `Err(NonFinite)` | `""` | `3.40282e38` | dp=1 sci=1 |
| 171 | `f32::NEG_INFINITY` | `0xff800000` | `Err(NonFinite)` | `""` | `-3.40282e38` | dp=1 sci=1 |
| 172 | `NaN payload 1` | `0x7f800001` | `Err(NonFinite)` | `""` | `3.40282e38` | dp=1 sci=1 |
| 173 | `NaN all ones` | `0x7fffffff` | `Err(NonFinite)` | `""` | `6.80565e38` | dp=1 sci=1 |

### Rounding on the digit string, not the exact value

| # | input literal | type | bits (hex) | output | Notation | note |
|---|---|---|---|---|---|---|
| 174 | `1.000045` | f32 | `0x3f800179` | `1.00005` | dp=1 sci=0 | exact value 1.00004494…, below the tie; dtoa digits `1.000045` end in 5 at digit 7, so up |
| 175 | `94.83927070257035` | f64 | `0x4057b5b69c7701f5` | `94.8392707025704` | dp=1 sci=0 | exact value 94.83927070257034586…, below the tie; digit 16 is a final 5, so up |
