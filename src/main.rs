use std::{env::args, io, io::Write};

struct VoteCounts {
    counts: Vec<VoteCount>,
}

struct VoteCount {
    candidate: String,
    votes: u32,
}

fn main() {
    let args: Vec<String> = args().collect();
    if args.len() <= 2 {
        println!("Usage ./election [candidates....]");
        return;
    }
    let mut candidates = Vec::new();
    for arg in args.iter().skip(1) {
        candidates.push(arg.clone());
    }
    print!("Enter number of voters: ");
    io::stdout().flush().unwrap();
    let mut voters = String::new();
    io::stdin()
        .read_line(&mut voters)
        .expect("Failed to read voters");
    let voters: usize = voters.trim().parse().expect("Invalid number of voters");
    let mut vote_counts = VoteCounts { counts: Vec::new() };
    for _ in 0..voters {
        let mut vote = String::new();
        print!("Enter vote: ");
        io::stdout().flush().unwrap();
        io::stdin()
            .read_line(&mut vote)
            .expect("Failed to read vote");
        let vote = vote.trim().to_string();
        if !candidates.contains(&vote) {
            println!("Invalid vote");
            continue;
        }
        if let Some(count) = vote_counts.counts.iter_mut().find(|c| c.candidate == vote) {
            count.votes += 1;
        } else {
            vote_counts.counts.push(VoteCount {
                candidate: vote,
                votes: 1,
            });
        }
    }
    vote_counts.counts.sort_by(|a, b| b.votes.cmp(&a.votes));
    for count in vote_counts.counts {
        println!("{}: {}", count.candidate, count.votes);
    }
}
