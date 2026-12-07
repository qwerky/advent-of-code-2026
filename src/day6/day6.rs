use std::{collections::HashMap, fs, io::{BufRead, BufReader}};

pub fn part1() {
    
    let reader = BufReader::new(fs::File::open("resources/day6/input.txt").expect("No file :("));

    let mut edges: HashMap<String, Vec<String>> = HashMap::new();
    for line in reader.lines() {

        // Line is in format of "a-b,c,d,e"
        // where a is a node with edges to b, c, d and e
        let line = line.expect("Failed to read line");
        
        let (left, right) = line.split_once('-').expect("No dash in line");
        let node = left.to_string();
        let destinations: Vec<String> = right.split(',').map(|d| d.to_string()).collect();

        // Add edges both ways
        for d in &destinations {
            edges.entry(d.clone()).or_default().push(node.clone());
        }
        edges.entry(node).or_default().extend(destinations);
    }

    // Part 2
    graph_viz(&edges);

    
    // Prune nodes which have < 4 edges until there is only one left
    loop {

        // Find the nodes to prune
        let mut to_prune = Vec::new();
        for (node, destinations) in &edges {
            if destinations.len() < 4 {
                to_prune.push(node.clone());
            }
        }

        for node in to_prune {
            // Remove the node
            let neighbours = edges.remove(&node).expect("Can't find node");

            // Remove edges from neighbours that point back to the node
            for neighbour in neighbours {
                if let Some(rev) = edges.get_mut(&neighbour) {
                    rev.retain(|n| n != &node);
                }

            }
        }

        if edges.len() == 1 {
            break;
        }
    }

    println!("Centre is {}", edges.keys().next().expect("Where did my node go?"));                  
}


// Write the graph in Graphviz DOT format
pub fn graph_viz(edges: &HashMap<String, Vec<String>>) {
    let mut lines: Vec<String> = Vec::new();

    for (node, destinations) in edges {
        for d in destinations {
            // Every edge is stored both ways, so only write it once
            if node < d {
                lines.push(format!("    \"{}\" -- \"{}\";", node, d));
            }
        }
    }
    lines.sort();

    let dot = format!("graph {{\n{}\n}}\n", lines.join("\n"));
    fs::write("resources/day6/graph.dot", dot).expect("Couldn't write graph.dot");
}
