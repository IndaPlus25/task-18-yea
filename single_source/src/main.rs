use std::{collections::BinaryHeap, io};

fn main() {
    let mut input = String::new();
    let mut instructions: Vec<usize>;
    let end: Vec<usize> = vec![0,0,0,0];

    // while there is still input, keep reading (even though EOF won't be sent)
    while io::stdin().read_line(&mut input).unwrap() > 0 {
        // parse the input and check if it's 0 0 0 0 (EOF equivalent), otherwise continue
        instructions = input.trim().split_ascii_whitespace().map(|n| n.parse().expect("Not numbers")).collect();
        if instructions == end {
            break;
        }

        // first input is a b c d (numbers), where a = total nodes, b = total connections, c = total queries and d = starting node
        // nodes is a vector with a vector for each node, where the individual vectors 
        // are used to keep track of connections the node has (destination index, weight)
        let mut nodes: Vec<Vec<(usize, usize)>> = vec![Vec::new(); instructions[0]];
        let queries = instructions[2];

        // Make each node have infinite weight before initialization so that Dijkstra's algorithm can calculate results correctly
        let mut weights = vec![usize::MAX; instructions[0]];
        // BinaryHeaps are very efficient for this type of algorithm as you can queue numbers from biggest to smallest
        let mut order: BinaryHeap<(i32, usize)> = std::collections::BinaryHeap::new();
        // Starting node should be at 0 for the algorithm
        weights[instructions[3]] = 0;
        order.push((0, instructions[3]));
        
        // loop to read every connection, a b c, a = start index, b = end index, c = "length"/difficulty/weight
        for _i in 0..instructions[1] {
            input.clear();
            io::stdin().read_line(&mut input).unwrap();
            instructions = input.trim().split_ascii_whitespace().map(|n| n.parse().expect("Not numbers")).collect();
            nodes[instructions[0]].push((instructions[1], instructions[2]));
        }

        // Main algorithm to calculate minimum weight, Dijkstra's algorithm. It checks a nodes possible
        // connections and assigns it a "weight"/"length" that is based on the path to get there. This value
        // will be the smallest one possible, which then affect further calculations on other nodes
        // because that node could be the smallest resistance
        // It has the time complexity log(M*log(n))
        while let Some((weight, u)) = order.pop() {
            // Since rust uses binarymaxheap, pop takes out the biggest value, and since the whole point of
            // Dijkstra's algorithm is to get the smallest values I make the values negative to flip the
            // order, and then make them positive again
            let weight = (-weight) as usize;
            if weight > weights[u] {continue};
            for (v, weight) in &nodes[u] {
                let new_weight = weights[u] + weight;
                if new_weight < weights[*v] {
                    weights[*v] = new_weight;
                    order.push((-(new_weight as i32), *v));
                }
            }
        }

        // Reads every query, a = node index, and it prints out the smallest value/weight/length
        // to get to that node from the starting node, or impossible if there are no connections between them
        for _query in 0..queries {
            input.clear();
            io::stdin().read_line(&mut input).unwrap();
            let index = input.trim().parse::<usize>().unwrap();
            if weights[index] == usize::MAX {
                println!("Impossible");
            } else {
                println!("{}", weights[index]);
            }
        }

        // I tried making something similar myself, but my first attempt was linear and didn't take into account
        // that the easiest path could be from a node past the target, 
        // and wouldn't have worked well with different starting points either way

        // for i in 0..nodes.len() {
        //     for (prev, weight) in backwards[i].iter().take(i) {
        //         let node_weight = nodes[*prev].weight + weight;
        //         if node_weight < nodes[i].weight {
        //             nodes[i].weight = node_weight;
        //         }
        //     }
        // }

        // if start == 0 {
        //     for query in 0..queries {
        //         input.clear();
        //         io::stdin().read_line(&mut input).unwrap();
        //         println!("{}", nodes[input.trim().parse::<usize>().unwrap()].weight);
        //     }
        // } else {
        //     // logic for path from non start node
        // }

        println!();
        input.clear();
    }
}