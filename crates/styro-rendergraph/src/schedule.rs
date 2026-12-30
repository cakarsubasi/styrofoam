//! Pass scheduling
//!

use std::hash::{DefaultHasher, Hasher};

use ahash::AHashMap;
use styro_rhi as rhi;

use crate::{
    LogicalId, Pass, PassId,
    resource::{AccessType, Stage},
};

#[derive(Default, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub(crate) struct PassOrder {
    /// Which submission the pass belongs to.
    /// Passes that perform readback will have a higher submission number
    /// than the pass that last writes to the resource being read back.
    submission: u32,
    /// Number of barrier dependencies that a pass has.
    /// This can be determined by counting hazards through the longest path from
    /// a pass to the beginning of the frame.
    level: u32,
    /// Type of pass
    /// Similar passes are sorted together to allow merging.
    kind: PassKind,
    /// Write attachments of render passes
    /// Render passes with the same attachments can be merged.
    attachment_hash: u64,
    /// The pass id
    /// If everything else compared equal up to this point, we sort based on
    /// pass creation order.
    id: usize,
}

mod pass_sort {
    use super::Pass;

    impl PartialEq for Pass<'_, '_> {
        fn eq(&self, other: &Self) -> bool {
            self.sort_key == other.sort_key
        }
    }

    impl Eq for Pass<'_, '_> {}

    impl Ord for Pass<'_, '_> {
        fn cmp(&self, other: &Self) -> std::cmp::Ordering {
            self.sort_key
                .as_ref()
                .unwrap()
                .cmp(&other.sort_key.as_ref().unwrap())
        }
    }

    impl PartialOrd for Pass<'_, '_> {
        fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
            Some(self.cmp(other))
        }
    }
}

/// A single use of a resource by a pass
#[derive(Clone, Copy)]
pub(crate) struct Access {
    pub resource: LogicalId,
    pub access: AccessType,
    pub stage: Stage,
}

/// Variant order is the order in which kinds execute within a batch. Host passes must come first,
/// as nothing else separates them from the passes reading their data.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum PassKind {
    #[default]
    Host = 0,
    Transfer = 1,
    Compute = 2,
    Raster = 3,
}

impl PassKind {
    fn of(accesses: &[Access]) -> Self {
        accesses
            .iter()
            .map(|access| match access.stage {
                Stage::Host => Self::Host,
                Stage::Transfer => Self::Transfer,
                Stage::Shader => Self::Compute,
                Stage::VertexInput | Stage::ColorAttachment => Self::Raster,
            })
            .max()
            .unwrap_or(Self::Host)
    }
}

/// How two dependent passes have to be synchronized
#[derive(Clone, Copy, PartialEq, Eq)]
enum Sync {
    /// Execution order is enough
    Order,
    /// Consecutive writes to the same attachments. They stay in one batch, but need a barrier
    /// between them for as long as each pass records its own render pass.
    Attachment,
    /// The consumer must be in a later batch than the producer
    Barrier,
}

struct Edge {
    from: PassId,
    to: PassId,
    sync: Sync,
    src: Stage,
    dst: Stage,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct BarrierInfo {
    pub before: rhi::Stage,
    pub after: rhi::Stage,
}

fn hash_attachments(accesses: &[Access]) -> u64 {
    let mut hasher = DefaultHasher::new();
    accesses
        .iter()
        .filter(|access| access.stage == Stage::ColorAttachment)
        .for_each(|elem| hasher.write_usize(elem.resource));
    hasher.finish()
}

fn infer_sync(src_stage: Stage, dst_stage: Stage, attachment_same: bool) -> Sync {
    match (src_stage, dst_stage) {
        (Stage::Host, _) => Sync::Order,
        (Stage::ColorAttachment, Stage::ColorAttachment) if attachment_same => Sync::Attachment,
        _ => Sync::Barrier,
    }
}

/// Edges are returned in order of `to`, and always have `from < to`
fn dependencies(passes: &[Pass], accesses: &[Access]) -> Vec<Edge> {
    #[derive(Default)]
    struct State {
        writer: Option<(PassId, Stage)>,
        readers: Vec<(PassId, Stage)>,
    }

    let mut states: AHashMap<LogicalId, State> = AHashMap::new();
    let mut edges = vec![];

    for (to, accesses) in passes
        .iter()
        .map(|pass| &accesses[pass.accesses])
        .enumerate()
    {
        for access in accesses.iter() {
            let state = states.entry(access.resource).or_default();
            let dst_stage = access.stage;
            let insert_edge = |(from, src_stage): (PassId, Stage)| {
                let src_hash = passes[from].sort_key.as_ref().unwrap().attachment_hash;
                let dst_hash = passes[to].sort_key.as_ref().unwrap().attachment_hash;
                (from != to).then_some(Edge {
                    from,
                    to,
                    sync: infer_sync(src_stage, dst_stage, src_hash == dst_hash),
                    src: src_stage,
                    dst: dst_stage,
                })
            };

            if let Some(writer) = state.writer {
                edges.extend(insert_edge(writer));
            }
            match access.access {
                AccessType::Read => state.readers.push((to, access.stage)),
                AccessType::Write => {
                    edges.extend(state.readers.drain(..).flat_map(insert_edge));
                    state.writer = Some((to, access.stage));
                }
            }
        }
    }
    edges
}

fn rhi_stage(stage: Stage, kind: PassKind) -> rhi::Stage {
    match stage {
        Stage::Host => rhi::Stage::HOST,
        Stage::Transfer => rhi::Stage::TRANSFER,
        Stage::Shader if kind == PassKind::Compute => rhi::Stage::COMPUTE_SHADER,
        Stage::Shader | Stage::VertexInput | Stage::ColorAttachment => rhi::Stage::ALL_GRAPHICS,
    }
}

/// Order passes, given the accesses of each in declaration order
pub(crate) fn schedule(passes: &mut [Pass], all_accesses: &[Access]) {
    for (id, (accesses, pass)) in passes
        .iter_mut()
        .map(|pass| (&all_accesses[pass.accesses], pass))
        .enumerate()
    {
        let kind = PassKind::of(accesses);
        let attachment_hash = hash_attachments(accesses);
        pass.sort_key = Some(PassOrder {
            submission: 0,
            level: 0,
            kind,
            attachment_hash,
            id,
        });
    }

    let edges = dependencies(passes, all_accesses);
    // The number of barriers on the longest path from each pass to the end of the frame. A single
    // reverse sweep is enough because of the edge ordering.
    // height property of a pass
    let mut num_levels = 0;
    for edge in edges.iter().rev() {
        let barrier = u32::from(edge.sync == Sync::Barrier);
        let value = passes[edge.from]
            .sort_key
            .as_ref()
            .unwrap()
            .level
            .max(passes[edge.to].sort_key.as_ref().unwrap().level + barrier);
        passes[edge.from].sort_key.as_mut().unwrap().level = value;
        num_levels = num_levels.max(value);
    }
    // Schedule as late as possible, so that e.g. a clear ends up next to the draws that follow it
    for pass in passes.iter_mut() {
        pass.sort_key
            .as_mut()
            .iter_mut()
            .for_each(|key| key.level = num_levels - key.level);
    }

    // Every barrier edge into a level is covered by the one barrier that starts that level
    let mut level_barriers: Vec<(rhi::Stage, rhi::Stage)> =
        vec![(rhi::Stage::NONE, rhi::Stage::NONE); (num_levels + 1) as usize];
    for edge in &edges {
        match edge.sync {
            Sync::Order => {}
            // TODO: eliminate this after implementing pass merging
            Sync::Attachment => {
                passes[edge.to].barrier = Some(BarrierInfo {
                    before: rhi::Stage::ALL_GRAPHICS,
                    after: rhi::Stage::ALL_GRAPHICS,
                });
            }
            Sync::Barrier => {
                let barrier =
                    &mut level_barriers[passes[edge.to].sort_key.as_ref().unwrap().level as usize];
                let src_kind = passes[edge.from].sort_key.as_ref().unwrap().kind;
                let dst_kind = passes[edge.to].sort_key.as_ref().unwrap().kind;
                let src = rhi_stage(edge.src, src_kind);
                let dst = rhi_stage(edge.dst, dst_kind);
                *barrier = (barrier.0 | src, barrier.1 | dst);
            }
        }
    }

    passes.sort();
    let mut level = 0;
    for pass in passes {
        if level == pass.sort_key.as_ref().unwrap().level {
            let (mut before, mut after) = level_barriers[level as usize];
            if let Some(barrier) = &pass.barrier {
                before |= barrier.before;
                after |= barrier.after;
            }
            pass.barrier = Some(BarrierInfo { before, after });
            level += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(resource: LogicalId, stage: Stage) -> Access {
        Access {
            resource,
            access: AccessType::Read,
            stage,
        }
    }

    fn write(resource: LogicalId, stage: Stage) -> Access {
        Access {
            resource,
            access: AccessType::Write,
            stage,
        }
    }

    /// Schedules the passes and returns their declaration indices in execution order, each with
    /// the barrier recorded before it
    fn run(declared: &[Vec<Access>]) -> Vec<(PassId, Option<(rhi::Stage, rhi::Stage)>)> {
        let mut accesses = vec![];
        let mut passes: Vec<_> = declared
            .iter()
            .map(|declared| {
                let start = accesses.len();
                accesses.extend_from_slice(declared);
                let span = (start..accesses.len()).into();
                Pass::new(None, |_| {}, span)
            })
            .collect();

        schedule(&mut passes, &accesses);

        passes
            .into_iter()
            .map(|pass| {
                let barrier = pass
                    .barrier
                    .map(|barrier| (barrier.before, barrier.after))
                    // A barrier between no stages does nothing
                    .filter(|&stages| stages != (rhi::Stage::NONE, rhi::Stage::NONE));
                (pass.sort_key.unwrap().id, barrier)
            })
            .collect()
    }

    #[test]
    fn ui_frame_is_batched() {
        use Stage::*;
        const ALL_GRAPHICS: rhi::Stage = rhi::Stage::ALL_GRAPHICS;
        const COPY: rhi::Stage = rhi::Stage::TRANSFER;

        let (target, swapchain, texture) = (0, 1, 2);
        let mut passes = vec![
            // 0: create frame buffer
            vec![write(target, ColorAttachment)],
            // 1: texture upload, 2: texture update
            vec![write(texture, Transfer)],
            vec![write(texture, Transfer)],
        ];
        // 3..9: upload and draw per mesh
        for buffer in 10..13 {
            passes.push(vec![write(buffer, Host)]);
            passes.push(vec![
                read(buffer, VertexInput),
                write(target, ColorAttachment),
                read(texture, Shader),
            ]);
        }
        // 9: copy to swapchain
        passes.push(vec![read(target, Transfer), write(swapchain, Transfer)]);

        let graphics = Some((ALL_GRAPHICS, ALL_GRAPHICS));
        assert_eq!(
            run(&passes),
            vec![
                (1, None),
                (2, Some((COPY, COPY))),
                (3, Some((COPY, ALL_GRAPHICS))),
                (5, None),
                (7, None),
                (0, None),
                (4, graphics),
                (6, graphics),
                (8, graphics),
                (9, Some((ALL_GRAPHICS, COPY))),
            ]
        );
    }

    #[test]
    fn independent_passes_share_a_batch() {
        let passes = [
            vec![write(0, Stage::Transfer)],
            vec![read(0, Stage::Shader), write(1, Stage::Shader)],
            vec![write(2, Stage::Transfer)],
            vec![read(2, Stage::Shader), write(3, Stage::Shader)],
        ];
        assert_eq!(
            run(&passes),
            vec![
                (0, None),
                (2, None),
                (1, Some((rhi::Stage::TRANSFER, rhi::Stage::COMPUTE_SHADER))),
                (3, None),
            ]
        );
    }

    #[test]
    fn write_waits_for_earlier_reads() {
        let passes = [
            vec![read(0, Stage::Shader), write(1, Stage::Shader)],
            vec![write(0, Stage::Transfer)],
        ];
        assert_eq!(
            run(&passes),
            vec![
                (0, None),
                (1, Some((rhi::Stage::COMPUTE_SHADER, rhi::Stage::TRANSFER))),
            ]
        );
    }
}
