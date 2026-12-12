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
gen_test!(
    day07,
    "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
",
    "10185,13797"
);
gen_test!(
    day08,
    "Seed: abcde
Password start: 60
Password length: 8
",
    "dceacbed",
    "edebcaac"
);
gen_test!(
    day09,
    "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
",
    "1853455",
    "2663193"
);
gen_test!(
    day10,
    "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
",
    "48384",
    "11424"
);
gen_test!(
    day11,
    "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359",
    "3545",
    "40"
);
gen_test!(
    day12,
    r#"Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##
"#,
    "19472200"
);
