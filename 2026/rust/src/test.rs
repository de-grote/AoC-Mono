macro_rules! gen_test {
    // only part 1
    ($day:ident, $input:literal, $part1:literal) => {
        mod $day {
            use super::*;
            use crate::$day::*;

            #[test]
            fn test_part1() {
                assert_eq!($day::part1($input).unwrap().to_string(), $part1);
            }
        }
    };
    // part 1 & 2 same input
    ($day:ident, $input:literal, $part1:literal, $part2:literal) => {
        gen_test!($day, $input, $input, $part1, $part2);
    };
    // part 1 & 2 different input
    ($day:ident, $input:literal, $input2:literal, $part1:literal, $part2:literal) => {
        mod $day {
            use super::*;
            use crate::$day::*;

            #[test]
            fn test_part1() {
                assert_eq!($day::part1($input).unwrap().to_string(), $part1);
            }

            #[test]
            fn test_part2() {
                assert_eq!($day::part2($input2).unwrap().to_string(), $part2);
            }
        }
    };
}

gen_test!(
    day01,
    "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
",
    "186276",
    "193050"
);
gen_test!(day02, "obbvb", "rybryb", "16", "32");
gen_test!(
    day03,
    "#.#.#
.....
#.#.#
.....
#.#.#
",
    "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
",
    "5",
    "6"
);
gen_test!(
    day04,
    "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
",
    "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
",
    "16",
    "16"
);
gen_test!(
    day05,
    "[9] [*9] [/2] [1->9] [oct] [bksp]",
    "4268",
    "35332647"
);
gen_test!(
    day06,
    "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
",
    "6",
    "12,22"
);
