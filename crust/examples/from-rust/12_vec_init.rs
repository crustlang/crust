// 같은 값으로 채운 Vec · A Vec filled with one value
// Rust 의 vec![값; 크기] 는 Vec::init(값, 크기) 가 됩니다. 대괄호 안의 ; 대신 함수 하나로 씁니다. 겹쳐 써도 되고, 하는 일은 똑같습니다.
// Rust vec![value; size] becomes Vec::init(value, size): one function instead of a ; inside brackets. It nests, and it does the very same work.

fn sieve(limit: usize) -> Vec<usize> {
    let mut crossed = vec![false; limit + 1];
    let mut primes = Vec::new();
    for n in 2..=limit {
        if !crossed[n] {
            primes.push(n);
            let mut multiple = n * n;
            while multiple <= limit {
                crossed[multiple] = true;
                multiple += n;
            }
        }
    }
    primes
}

fn main() {
    println!("{:?}", sieve(30));
    let mut grid = vec![vec![0u8; 4]; 3];
    grid[1][2] = 7;
    println!("{:?}", grid);
    let names = vec![String::from("crust"); 2];
    let listed = vec![1, 2, 3];
    println!("{:?} {:?}", names, listed);
}
