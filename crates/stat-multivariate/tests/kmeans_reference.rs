//! K-means from given starting centres compared with scikit-learn 1.10
//! (`KMeans(init=…, n_init=1, algorithm="lloyd", tol=0)`) and R 4.3
//! (`kmeans(x, centers, algorithm = "Lloyd")`); see
//! `tests/data/kmeans_reference.py` and `kmeans_reference.R`, which made
//! `tests/data/kmeans_reference.json`. Both run Lloyd's algorithm from the
//! same rows, so the partition must be identical and the centres and the
//! within-cluster sum of squares equal to rounding.

use stat_core::accuracy::record_value;
use stat_data::{JsonValue, parse_json};
use stat_multivariate::{KMeansOptions, k_means_from_centers};

fn nums(v: &JsonValue) -> Vec<f64> {
    v.as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect()
}

fn rows(v: &JsonValue) -> Vec<Vec<f64>> {
    v.as_array().unwrap().iter().map(nums).collect()
}

fn close(got: f64, want: f64, rel: f64, what: &str) {
    let allowed = rel * want.abs().max(1.0);
    record_value(file!(), what, got, want, allowed);
    assert!((got - want).abs() <= allowed, "{what}: {got} vs {want}");
}

#[test]
fn lloyd_from_given_centres_matches_scikit_learn_and_r() {
    let reference = parse_json(include_str!("data/kmeans_reference.json")).unwrap();
    let cases = reference.get("cases").unwrap().as_array().unwrap();
    assert_eq!(cases.len(), 4);
    for case in cases {
        let name = case.get("name").unwrap().as_str().unwrap();
        let points = rows(case.get("points").unwrap());
        let start_rows: Vec<usize> = nums(case.get("start_rows").unwrap()).iter().map(|&r| r as usize).collect();
        let starts: Vec<Vec<f64>> = start_rows.iter().map(|&r| points[r].clone()).collect();
        let options = KMeansOptions { max_iterations: 1000, ..KMeansOptions::new(starts.len()) };
        let fit = k_means_from_centers(&points, &starts, &options, false).unwrap();
        assert!(fit.from_given_centers);
        for tool in ["sklearn", "r"] {
            let want = case.get(tool).unwrap();
            let labels: Vec<usize> = nums(want.get("labels").unwrap()).iter().map(|&l| l as usize).collect();
            // AnovaCraft numbers clusters by first appearance; map them onto the reference's.
            let k = starts.len();
            let mut map = vec![usize::MAX; k];
            for (&ours, &theirs) in fit.assignments.iter().zip(&labels) {
                if map[ours] == usize::MAX {
                    map[ours] = theirs;
                }
                assert_eq!(map[ours], theirs, "{name} vs {tool}: the partitions differ");
            }
            let centers = rows(want.get("centers").unwrap());
            for (ours, c) in fit.centers.iter().enumerate() {
                for (j, (&g, &w)) in c.iter().zip(&centers[map[ours]]).enumerate() {
                    close(g, w, 1e-12, &format!("k-means {name} centre {ours} coordinate {j} vs {tool}"));
                }
            }
            let w_total = want.get("within_ss_total").unwrap().as_f64().unwrap();
            close(fit.total_within_ss(), w_total, 1e-12, &format!("k-means {name} total within SS vs {tool}"));
            if tool == "r" {
                let per = nums(want.get("within_ss").unwrap());
                for (ours, &w) in fit.within_ss.iter().enumerate() {
                    close(w, per[map[ours]], 1e-11, &format!("k-means {name} within SS of cluster {ours} vs R"));
                }
            }
        }
    }
}
