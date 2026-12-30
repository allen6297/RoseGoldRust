# expect: cannot pass Int to 'parse'
import parsing.csv;

fn main(): Int {
    print(len(try csv.parse(1)));
    return 0;
}
