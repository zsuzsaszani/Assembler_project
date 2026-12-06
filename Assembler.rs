use std::collections::HashMap;
use std::fs::write;
use std::fs::File;
use std::io::{self, BufRead, BufReader};

fn main() -> io::Result<()> {
    let input = read_from_stdin()?;
    let cleaned_input = remove_comments(input);

    let symb_table = create_symbol_table();
    let (labelled_table, _) = labels(&cleaned_input, &symb_table);
    let binary_output = switch_a_c(&cleaned_input, &labelled_table);

    for line in binary_output {
        println!("{}", line);
    }

    let mut symbol_table = create_symbol_table();

    Ok(())
}

fn reading_file(filename: &str) -> io::Result<Vec<String>> {
    let file = File::open(filename)?;
    let reader = BufReader::new(file);

    reader.lines().collect()
}

fn remove_comments(input: Vec<String>) -> Vec<String> {
    let mut cleaned = Vec::new();

    for line in input {
        let without_comment = line.split("//").next().unwrap_or("");

        let trimmed: String = without_comment
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect();
        if !trimmed.is_empty() {
            cleaned.push(trimmed);
        }
    }
    cleaned
}

fn switch_a_c(input: &[String], table1: &HashMap<String, u16>) -> Vec<String> {
    let mut table = table1.clone();
    let mut result = Vec::new();
    let mut next_variable_address = 16;
    for line in input {
        if line.starts_with('@') {
            if line[1..].parse::<i32>().is_ok() {
                let number = line[1..].parse::<i16>().unwrap();
                result.push(a_instructions(number));
            } else if table.contains_key(&line[1..]) {
                let var_name = &line[1..];
                let memory_address = table.get(var_name).unwrap();
                result.push(a_instructions(*memory_address as i16));
            } else {
                table.insert(line[1..].to_string(), next_variable_address);
                result.push(a_instructions(next_variable_address as i16));
                next_variable_address += 1;
            }
        } else if line.contains('=') || line.contains(';') || line == "M" {
            result.push(c_instructions(line));
        }
    }
    result
}

fn a_instructions(mut n: i16) -> String {
    let mut result = Vec::<i16>::new();
    let mut last: i16 = 0;

    while n >= 1 {
        last = n % 2;
        result.insert(0, last);
        n = n - last;
        n = n / 2;
    }

    while result.len() < 16 {
        result.insert(0, 0);
    }

    result.into_iter().map(|bit| bit.to_string()).collect()
}

fn c_instructions(mut input: &str) -> String {
    let mut dest: &str = "null";
    let mut comp: &str = "";
    let mut jump: &str = "null";
    let mut result: String = String::new();

    let mut remaining: &str = input;

    if let Some((left, right)) = remaining.split_once('=') {
        dest = left;
        remaining = right;
    }

    if let Some((left, right)) = remaining.split_once(';') {
        comp = left;
        jump = right;
    } else {
        comp = remaining;
    }

    let comp_map = create_comp_map();
    let dest_map = create_dest_map();
    let jump_map = create_jump_map();

    let comp_num = comp_map.get(comp);
    let dest_num = dest_map.get(dest);
    let jump_num = jump_map.get(jump);
    let a_bit = if comp.contains('M') { "1" } else { "0" };

    result.push_str("111");
    result.push_str(a_bit);
    result.push_str(comp_num.unwrap());
    result.push_str(dest_num.unwrap());
    result.push_str(jump_num.unwrap());

    result
}

fn create_comp_map() -> HashMap<&'static str, &'static str> {
    let mut map = HashMap::new();

    map.insert("0", "101010");
    map.insert("1", "111111");
    map.insert("-1", "111010");
    map.insert("D", "001100");
    map.insert("A", "110000");
    map.insert("M", "110000");
    map.insert("!D", "001101");
    map.insert("!A", "110001");
    map.insert("!M", "110001");
    map.insert("-D", "001111");
    map.insert("-A", "110011");
    map.insert("-M", "110011");
    map.insert("D+1", "011111");
    map.insert("A+1", "110111");
    map.insert("M+1", "110111");
    map.insert("D-1", "001110");
    map.insert("A-1", "110010");
    map.insert("M-1", "110010");
    map.insert("D+A", "000010");
    map.insert("D+M", "000010");
    map.insert("D-A", "010011");
    map.insert("D-M", "010011");
    map.insert("A-D", "000111");
    map.insert("M-D", "000111");
    map.insert("D&A", "000000");
    map.insert("D&M", "000000");
    map.insert("D|A", "010101");
    map.insert("D|M", "010101");

    map
}

fn create_dest_map() -> HashMap<&'static str, &'static str> {
    let mut map = HashMap::new();

    map.insert("null", "000");
    map.insert("M", "001");
    map.insert("D", "010");
    map.insert("MD", "011");
    map.insert("A", "100");
    map.insert("AM", "101");
    map.insert("AD", "110");
    map.insert("AMD", "111");

    map
}

fn create_jump_map() -> HashMap<&'static str, &'static str> {
    let mut map = HashMap::new();

    map.insert("null", "000");
    map.insert("JGT", "001");
    map.insert("JEQ", "010");
    map.insert("JGE", "011");
    map.insert("JLT", "100");
    map.insert("JNE", "101");
    map.insert("JLE", "110");
    map.insert("JMP", "111");

    map
}

fn create_symbol_table() -> HashMap<String, u16> {
    let mut symbol_table = HashMap::new();

    symbol_table.insert("SP".to_string(), 0);
    symbol_table.insert("LCL".to_string(), 1);
    symbol_table.insert("ARG".to_string(), 2);
    symbol_table.insert("THIS".to_string(), 3);
    symbol_table.insert("THAT".to_string(), 4);

    symbol_table.insert("SCREEN".to_string(), 16384);
    symbol_table.insert("KBD".to_string(), 24576);

    for i in 0..=15 {
        let register_name = format!("R{}", i);
        symbol_table.insert(register_name, i);
    }

    symbol_table
}

fn labels(input: &Vec<String>, table: &HashMap<String, u16>) -> (HashMap<String, u16>, u16) {
    let mut new_table: HashMap<String, u16> = table.clone();
    let mut rom_address = 0;
    for line in input {
        if line.starts_with('(') {
            if table.contains_key(line.trim()) {
                continue;
            } else {
                let label_name = &line[1..line.len() - 1];
                new_table.insert(label_name.to_string(), rom_address);
            }
        } else {
            rom_address += 1;
        }
    }
    (new_table, rom_address)
}

fn read_from_stdin() -> io::Result<Vec<String>> {
    let stdin = io::stdin();
    stdin.lock().lines().collect()
}
