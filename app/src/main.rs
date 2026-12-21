bg_thread_macro::start_background_thread!();

fn main() {
    println!("hello");
}

#[cfg(test)]
mod tests {
    #[test]
    fn it_runs() {
        assert_eq!(1 + 1, 2);
    }
}
