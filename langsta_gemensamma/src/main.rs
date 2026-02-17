use std::io;

fn main() {
    let mut input = String::new();
    loop {
        println!("Write count to start counting the longest common substring or exit to exit: ");
        input.clear();
        io::stdin().read_line(&mut input).unwrap();

        if input.trim() == "exit" {
            break;
        } else if input.trim() == "count" {
            // Read the two strings into char vectors to be able to compare them
            println!("Input two strings on two seperate lines: ");
            input.clear();
            io::stdin().read_line(&mut input).unwrap();
            let string1: Vec<char> = input.trim().chars().collect();

            input.clear();
            io::stdin().read_line(&mut input).unwrap();
            let string2: Vec<char> = input.trim().chars().collect();

            let mut count = 0;
            
            let length1 = string1.len();
            let length2 = string2.len();
            // two dimensional vector to keep track of matches between characters that also works
            // for multiple hits of the same character, not just once or twice, which is why it needed to be two dimensional
            // the first column and row will be empty so that there is no out of bounds troubles in the loops
            // Example for how it would look like in the vector when matching the strings "apple" and "pineapples"
            //     p i n e a p p l e s
            //   0 0 0 0 0 0 0 0 0 0 0
            // a 0 0 0 0 0 1 0 0 0 0 0
            // p 0 1 0 0 0 0 2 1 0 0 0
            // p 0 1 0 0 0 0 1 3 0 0 0
            // l 0 0 0 0 0 0 0 0 4 0 0
            // e 0 0 0 0 1 0 0 0 0 5 0
            let mut tracker = vec![vec![0;length2+1];length1+1];
        
            // the main loop to calculate the longest substring. It is a nested for loop
            // and works by matching every single character of the second string for each
            // character in the first, making it O(n*m). If the letter is a match, it checks
            // to the top left of the current position in the 2d vector and adds +1 to it, making it be able
            // to count multiple substrings at the same time
            // To avoid out of bounds issues you iterate 1..max and add padding zeroes to the vector
            for i in 1..=length1  {
                for j in 1..=length2 {
                    if string1[i-1] == string2[j-1] {
                        tracker[i][j] = tracker[i-1][j-1] + 1;
                        if tracker[i][j] > count {
                            count += 1; // only possible to increment by one each time the max count increases
                        }
                    } 
                }
            }

            println!("Length of longest common substring: {}", count);
        }
    }
}
