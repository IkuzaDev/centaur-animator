use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub enum State {
    Waiting,
    Running,
    Done,
    Failed,
    Cancelled,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Activity {
    pub title: String,
    pub detail: String,
    pub state: State,
    pub elapsed_ms: u64,
}
pub fn describe(action: &crate::ai_actions::Action) -> String {
    use crate::ai_actions::Action::*;
    match action {
        SearchProject { query } => format!("Mencari konteks proyek: {query}"),
        InspectMotion { placement, .. } => format!("Memeriksa gerakan avatar #{placement}"),
        AnimateTranslation { keys, .. } => {
            format!("Memindahkan avatar melalui {} titik", keys.len())
        }
        AnimateMotion { keys, .. } => {
            format!("Menganimasikan {} waypoint dengan easing", keys.len())
        }
        UpdatePlan { steps } => format!("Memperbarui rencana {} langkah", steps.len()),
        Inspect => "Memeriksa proyek".into(),
        InspectFrames { start, count, .. } => format!("Membaca {count} frame mulai #{start}"),
        FaceFrames { start, end, .. } => format!("Merekam wajah pada frame {start}–{end}"),
        Face {
            placement, time, ..
        } => format!("Merekam wajah avatar #{placement} pada {time:.2}s"),
        PatchAvatar { placement, .. } => format!("Mengubah penampilan avatar #{placement}"),
        EditBone { index, .. } => format!("Mengedit tulang #{index}"),
        MoveJoint { index, .. } => format!("Menggerakkan sendi #{index} dengan IK"),
        AssignPart { slot, .. } => format!("Memasang part {slot:?}"),
        FitAttachment { prop, .. } => format!("Menyesuaikan attachment #{prop}"),
        SetFrames { frames, .. } => format!("Menulis {} frame", frames.len()),
        DeleteFrames { count, .. } => format!("Menghapus {count} frame"),
        SetCaption { .. } => "Mengatur subtitle".into(),
        SetScript { .. } => "Mengatur naskah dan scene".into(),
        Editor { command, .. } => format!("Kontrol editor: {command:?}"),
        SetProject { name, .. } => format!("Mengatur proyek: {name}"),
        AddAvatar { name, .. } => format!("Membuat avatar: {name}"),
        EditAvatar { placement, .. } => format!("Mengedit avatar #{placement}"),
        MoveAvatar { placement, .. } => format!("Mengatur posisi avatar #{placement}"),
        AddProp { asset, .. } => format!("Membuat properti: {}", asset.name),
        EditProp { asset_index, .. } => format!("Mengedit aset properti #{asset_index}"),
        MoveProp { placement, .. } => format!("Mengatur properti #{placement}"),
        Attach { prop, hero, .. } => format!("Memasang properti #{prop} ke avatar #{hero}"),
        Detach { prop } => format!("Melepas properti #{prop}"),
        Pose { placement, .. } => format!("Mengatur pose avatar #{placement}"),
        Keyframe { time, .. } => format!("Merekam keyframe {time:.2}s"),
        AddScenes { plan, .. } => format!("Membangun {} scene animasi", plan.scenes.len()),
        EditScene { index, .. } => format!("Mengedit scene #{index}"),
        RemoveAvatar { placement } => format!("Menghapus placement avatar #{placement}"),
        RemoveProp { placement } => format!("Menghapus placement properti #{placement}"),
        Seek { time } => format!("Memindahkan playhead ke {time:.2}s"),
        Playback { playing } => if *playing {
            "Memutar preview"
        } else {
            "Menghentikan preview"
        }
        .into(),
        SaveProject => "Membuka dialog simpan".into(),
        ExportVideo => "Meminta ekspor video".into(),
        Undo => "Membatalkan perubahan".into(),
        Redo => "Mengulangi perubahan".into(),
    }
}
