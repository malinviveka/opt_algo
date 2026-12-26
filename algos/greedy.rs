/// Placement step of the greedy algo
///
/// Defines how to create an empty sol. and how to add a single item to a partial
/// solution. It is the same for all selection strategies.
pub trait Placement<Item, Sol> { // traits = promise w/o behavior: any type that implements this, can do these things
    /// Creates an empty (partial) solution.
    fn empty_sol(&self) -> Sol;
    /// Adds item to the partial solution, modifying in-place
    fn add_to_sol(&self, solution: &mut Sol, item: Item);
}

/// Selection strategy
pub trait Selection<Item> {
    ///Returns all items in the order in which they are to be processed
    fn order_items(&self) -> Vec<Item>;
}

/// Generic greedy algorithm.
///
/// Builds a solution from scratch. It asks sel for the order of the items,
/// starts with an empty sol. from pl and adds the items one by one in that order.
/// Items are never reconsidered once placed.
///
/// Both strats are only borrowed so they can be reused for several runs.
///
/// # Arguments
/// * sel - selection strat (order of the items)
/// * pl - placement strat (empty solution and add step)
///
/// # Returns
/// The completed Solution.
pub fn greedy<Item, Sol, Sel: Selection<Item>, Pl: Placement<Item, Sol>>(
    sel: &Sel,
    pl: &Pl,
) -> Sol {
    let mut partial_sol = pl.empty_sol();
    let items = sel.order_items();
    for item in items {
        pl.add_to_sol(&mut partial_sol, item);
    }
    return partial_sol;
}

#[cfg(test)]
mod tests {
    use super::*;

    // Toy problem 1: items are numbers, solution is a list

    /// Selection strategy that owns the numbers and returns them sorted.
    struct SortedNumbers {
        numbers: Vec<i32>,
        descending: bool,
    }

    impl Selection<i32> for SortedNumbers {
        fn order_items(&self) -> Vec<i32> {
            let mut v = self.numbers.clone();
            v.sort();
            if self.descending {
                v.reverse();
            }
            return v;
        }
    }

    /// Placement that just appends. It needs no data, so it has no fields.
    struct PushBack;

    impl Placement<i32, Vec<i32>> for PushBack {
        fn empty_sol(&self) -> Vec<i32> {
            Vec::new()
        }
        fn add_to_sol(&self, sol: &mut Vec<i32>, item: i32) {
            sol.push(item);
        }
    }

    #[test]
    fn greedy_follows_descending_order() {
        let sel = SortedNumbers {
            numbers: vec![3, 1, 4, 1, 5, 9, 2],
            descending: true,
        };
        let result = greedy(&sel, &PushBack);
        assert_eq!(result, vec![9, 5, 4, 3, 2, 1, 1]);
    }

    #[test]
    fn greedy_follows_ascending_order() {
        // same algorithm, different selection strategy
        let sel = SortedNumbers {
            numbers: vec![3, 1, 4, 1, 5, 9, 2],
            descending: false,
        };
        let result = greedy(&sel, &PushBack);
        assert_eq!(result, vec![1, 1, 2, 3, 4, 5, 9]);
    }

    #[test]
    fn greedy_with_no_items_returns_empty_solution() {
        let sel = SortedNumbers {
            numbers: vec![],
            descending: true,
        };
        let result = greedy(&sel, &PushBack);
        assert!(result.is_empty());
    }

    #[test]
    fn strategies_can_be_reused() {
        // greedy only borrows the strategies, so they can be used twice
        let sel = SortedNumbers {
            numbers: vec![2, 7, 1],
            descending: true,
        };
        let first = greedy(&sel, &PushBack);
        let second = greedy(&sel, &PushBack);
        assert_eq!(first, second);
    }

    // Toy problem 2: a completely different solution type

    /// Items are words, the "solution" is a single String built up piece by piece.
    struct Words(Vec<&'static str>);

    impl Selection<&'static str> for Words {
        fn order_items(&self) -> Vec<&'static str> {
            let mut v = self.0.clone();
            v.sort_by_key(|w| w.len()); // shortest first
            v
        }
    }

    struct Concatenate;

    impl Placement<&'static str, String> for Concatenate {
        fn empty_sol(&self) -> String {
            String::new()
        }
        fn add_to_sol(&self, sol: &mut String, item: &'static str) {
            sol.push_str(item);
        }
    }

    #[test]
    fn greedy_works_for_a_different_problem_without_changes() {
        let sel = Words(vec!["ccc", "a", "bb"]);
        let result = greedy(&sel, &Concatenate);
        assert_eq!(result, "abbccc");
    }
}
