mod algorithm;
mod error;
mod shortest_paths;

#[cfg(test)]
mod tests;

pub use algorithm::floyd_warshall;
pub use error::FloydWarshallError;
pub use shortest_paths::ShortestPaths;
