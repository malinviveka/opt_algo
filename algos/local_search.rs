/// A neighborhood for local search.
///
/// It defined which solutions are reachable from a given sol. in one step
/// and how good a sol. is.
///
/// The trait is generic in the solution type Sol and knows nothing about the concrete opt. prob.
pub trait Neighborhood<Sol> {
    /// Returns all neighbors of sol.
    /// The returned solutions are independent copies and do not bottow from sol.
    fn get_neighbors(&self, sol: &Sol) -> Vec<Sol>; //TODO: change return type to Move -> neighbor only described, not built -> change is being rated, only selected change will be executed, only affects this file + concrete neighborhoods

    /// Returns the cost of sol. Lower is better.
    fn cost(&self, sol: &Sol) -> f64;
}

/// Min. improvement for a neighbor to count as better.
/// Guard against endless tiny improvements caused by noise
const EPSILON: f64 = 1e-9;

/// Generic local search for minimization problems.
///
/// Starting from start, the search repeatedly moves to a neighbor with strictly
/// lower cost (by more than EPSILON) and stops at first neighbor that is better.
///
/// # Arguments
/// * start - initial sol.
/// * n - neighborhood defining neighbors and cost
///
/// # Returns
/// The local optimum that was reached.
pub fn local_search<Sol, N: Neighborhood<Sol>>(start: Sol, n: &N) -> Sol {
    let mut current = start;
    let mut current_cost = n.cost(&current);

    loop {
        let mut improved = false;

        for neighbor in n.get_neighbors(&current) {
            let neighbor_cost = n.cost(&neighbor);
            if neighbor_cost < current_cost - EPSILON {
                current = neighbor;
                current_cost = neighbor_cost;
                improved = true;
                break; //TODO consider best improvement instead of first
            }
        }
        if !improved {
            return current; //local optimum
        }
    }
}
