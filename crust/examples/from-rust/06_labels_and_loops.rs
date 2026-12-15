// 라벨 블록과 값을 내는 loop → goto · Labelled blocks and value loops become goto
// 'search: { ... break 'search v; ... } 처럼 값을 내는 라벨 블록은 { ... } search: 와 goto search 로 씁니다.
// 값은 미리 선언한 변수에 넣고 goto 로 블록을 빠져나갑니다. 값을 내는 loop 도 C 처럼 변수에 넣고 break 합니다.
// A labelled block that gives a value, 'search: { ... break 'search v; ... }, is written { ... } search: with goto search.
// The value goes into a variable declared before, and goto leaves the block. A loop that gives a value does the same with break, as C does.

fn find(grid: &[[u32; 3]; 3], wanted: u32) -> Option<(usize, usize)> {
    let found = 'search: {
        for (row, line) in grid.iter().enumerate() {
            for (col, value) in line.iter().enumerate() {
                if *value == wanted {
                    break 'search Some((row, col));
                }
            }
        }
        None
    };
    found
}

fn first_square_over(limit: u32) -> u32 {
    let mut n = 0;
    let square = loop {
        n += 1;
        if n * n > limit {
            break n * n;
        }
    };
    square
}

fn main() {
    let grid = [[1, 2, 3], [4, 5, 6], [7, 8, 9]];
    println!("{:?} {:?}", find(&grid, 6), find(&grid, 10));
    println!("{}", first_square_over(50));
}
