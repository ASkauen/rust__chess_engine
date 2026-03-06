use std::time::Instant;

use crate::{
    move_encoder::Move, move_generator::generate, move_list::MoveList, position::Position,
};

pub fn perft(pos: &mut Position, depth: u32) -> u64 {
    if depth == 0 {
        return 1;
    }

    let moves = generate(pos);

    if depth == 1 {
        return moves.len() as u64;
    }

    let mut nodes = 0u64;

    for mv in moves.iter() {
        let undo = pos.make_move(&mv);
        nodes += perft(pos, depth - 1);
        pos.unmake_move(undo);
    }

    nodes
}

pub fn perft_divide(pos: &mut Position, depth: u32) -> Vec<(Move, u64)> {
    let moves = generate(pos);

    let mut out = Vec::new();

    for mv in moves.iter() {
        let undo = pos.make_move(&mv);
        let nodes = perft(pos, depth - 1);
        pos.unmake_move(undo);
        out.push((mv, nodes));
    }

    out
}

pub fn run_perft(mut pos: Position, depth: u32) {
    let start = Instant::now();
    let nodes = perft(&mut pos, depth);
    let elapsed = start.elapsed().as_secs_f64();

    println!("depth: {}", depth);
    println!("nodes: {}", nodes);
    println!("time: {:.3}s", elapsed);

    if elapsed > 0.0 {
        println!("nps: {:.0}", nodes as f64 / elapsed);
    }
}

pub fn run_perft_divide(mut pos: Position, depth: u32) {
    let start = Instant::now();
    let divide = perft_divide(&mut pos, depth);

    let mut total = 0u64;
    for (mv, nodes) in divide {
        println!("{}: {}", mv.to_uci(), nodes);
        total += nodes;
    }

    let elapsed = start.elapsed().as_secs_f64();
    println!("total: {}", total);
    println!("time: {:.3}s", elapsed);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::position::Position;

    #[test]
    fn perft_startpos() {
        let mut pos = Position::new();
        assert_eq!(perft(&mut pos, 1), 20);
        assert_eq!(perft(&mut pos, 2), 400);
        assert_eq!(perft(&mut pos, 3), 8902);
        assert_eq!(perft(&mut pos, 4), 197281);
        assert_eq!(perft(&mut pos, 5), 4865609);
        assert_eq!(perft(&mut pos, 6), 119060324);
    }

    #[test]
    fn perft_kiwipete() {
        let mut pos = Position::from_fen(
            "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1".into(),
        );
        assert_eq!(perft(&mut pos, 1), 48);
        assert_eq!(perft(&mut pos, 2), 2039);
        assert_eq!(perft(&mut pos, 3), 97862);
        assert_eq!(perft(&mut pos, 4), 4085603);
        assert_eq!(perft(&mut pos, 5), 193690690);
    }

    #[test]
    fn perft_position_3() {
        let mut pos = Position::from_fen("8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1".into());
        assert_eq!(perft(&mut pos, 1), 14);
        assert_eq!(perft(&mut pos, 2), 191);
        assert_eq!(perft(&mut pos, 3), 2812);
        assert_eq!(perft(&mut pos, 4), 43238);
        assert_eq!(perft(&mut pos, 5), 674624);
    }

    #[test]
    fn perft_position_4() {
        let mut pos = Position::from_fen(
            "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1".into(),
        );
        assert_eq!(perft(&mut pos, 1), 6);
        assert_eq!(perft(&mut pos, 2), 264);
        assert_eq!(perft(&mut pos, 3), 9467);
        assert_eq!(perft(&mut pos, 4), 422333);
        assert_eq!(perft(&mut pos, 5), 15833292);
    }

    #[test]
    fn perft_position_5() {
        let mut pos =
            Position::from_fen("rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8".into());
        assert_eq!(perft(&mut pos, 1), 44);
        assert_eq!(perft(&mut pos, 2), 1486);
        assert_eq!(perft(&mut pos, 3), 62379);
        assert_eq!(perft(&mut pos, 4), 2103487);
        assert_eq!(perft(&mut pos, 5), 89941194);
    }

    #[test]
    fn perft_position_5_divide() {
        let mut pos =
            Position::from_fen("rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8".into());

        run_perft_divide(pos, 3);
    }

    #[test]
    fn perft_position_6() {
        let mut pos = Position::from_fen(
            "r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - - 0 10".into(),
        );
        assert_eq!(perft(&mut pos, 1), 46);
        assert_eq!(perft(&mut pos, 2), 2079);
        assert_eq!(perft(&mut pos, 3), 89890);
        assert_eq!(perft(&mut pos, 4), 3894594);
        assert_eq!(perft(&mut pos, 5), 164075551);
    }
}
