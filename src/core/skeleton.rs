use serde::{Deserialize, Serialize};
pub type BoneId = usize;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BoneRole {
    Root,
    Pelvis,
    Torso,
    Neck,
    Head,
    ShoulderL,
    ShoulderR,
    UpperArmL,
    UpperArmR,
    LowerArmL,
    LowerArmR,
    HandL,
    HandR,
    ThighL,
    ThighR,
    ShinL,
    ShinR,
    FootL,
    FootR,
    Helper,
    Accessory,
}
impl BoneRole {
    pub const ALL: [BoneRole; 21] = [
        BoneRole::Root,
        BoneRole::Pelvis,
        BoneRole::Torso,
        BoneRole::Neck,
        BoneRole::Head,
        BoneRole::ShoulderL,
        BoneRole::ShoulderR,
        BoneRole::UpperArmL,
        BoneRole::UpperArmR,
        BoneRole::LowerArmL,
        BoneRole::LowerArmR,
        BoneRole::HandL,
        BoneRole::HandR,
        BoneRole::ThighL,
        BoneRole::ThighR,
        BoneRole::ShinL,
        BoneRole::ShinR,
        BoneRole::FootL,
        BoneRole::FootR,
        BoneRole::Helper,
        BoneRole::Accessory,
    ];
    pub fn rig_id(self) -> &'static str {
        match self {
            Self::Root => "root",
            Self::Pelvis => "pinggul",
            Self::Torso => "badan",
            Self::Neck => "leher",
            Self::Head => "kepala",
            Self::ShoulderL => "bahu.L",
            Self::ShoulderR => "bahu.R",
            Self::UpperArmL => "lengan_atas.L",
            Self::UpperArmR => "lengan_atas.R",
            Self::LowerArmL => "lengan_bawah.L",
            Self::LowerArmR => "lengan_bawah.R",
            Self::HandL => "tangan.L",
            Self::HandR => "tangan.R",
            Self::ThighL => "paha.L",
            Self::ThighR => "paha.R",
            Self::ShinL => "betis.L",
            Self::ShinR => "betis.R",
            Self::FootL => "kaki.L",
            Self::FootR => "kaki.R",
            Self::Helper => "helper",
            Self::Accessory => "aksesori",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            BoneRole::Root => "root",
            BoneRole::Pelvis => "pinggul",
            BoneRole::Torso => "badan",
            BoneRole::Neck => "leher",
            BoneRole::Head => "kepala",
            BoneRole::ShoulderL => "bahu kiri",
            BoneRole::ShoulderR => "bahu kanan",
            BoneRole::UpperArmL => "lengan atas kiri",
            BoneRole::UpperArmR => "lengan atas kanan",
            BoneRole::LowerArmL => "lengan bawah kiri",
            BoneRole::LowerArmR => "lengan bawah kanan",
            BoneRole::HandL => "tangan kiri",
            BoneRole::HandR => "tangan kanan",
            BoneRole::ThighL => "paha kiri",
            BoneRole::ThighR => "paha kanan",
            BoneRole::ShinL => "betis kiri",
            BoneRole::ShinR => "betis kanan",
            BoneRole::FootL => "kaki kiri",
            BoneRole::FootR => "kaki kanan",
            BoneRole::Helper => "pembantu",
            BoneRole::Accessory => "aksesoris",
        }
    }
    pub fn lang_key(self) -> &'static str {
        match self {
            BoneRole::Root => "root",
            BoneRole::Pelvis => "pelvis",
            BoneRole::Torso => "torso",
            BoneRole::Neck => "neck",
            BoneRole::Head => "head",
            BoneRole::ShoulderL => "shoulder_l",
            BoneRole::ShoulderR => "shoulder_r",
            BoneRole::UpperArmL => "upperarm_l",
            BoneRole::UpperArmR => "upperarm_r",
            BoneRole::LowerArmL => "lowerarm_l",
            BoneRole::LowerArmR => "lowerarm_r",
            BoneRole::HandL => "hand_l",
            BoneRole::HandR => "hand_r",
            BoneRole::ThighL => "thigh_l",
            BoneRole::ThighR => "thigh_r",
            BoneRole::ShinL => "shin_l",
            BoneRole::ShinR => "shin_r",
            BoneRole::FootL => "foot_l",
            BoneRole::FootR => "foot_r",
            BoneRole::Helper => "helper",
            BoneRole::Accessory => "accessory",
        }
    }
    pub fn from_key(k: &str) -> Option<BoneRole> {
        BoneRole::ALL
            .iter()
            .copied()
            .find(|r| r.lang_key() == k || r.rig_id() == k)
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bone {
    pub name: String,
    pub role: BoneRole,
    pub parent: Option<BoneId>,
    pub x: f32,
    pub y: f32,
    pub angle: f32,
    pub len: f32,
    pub width: f32,
    pub visible: bool,
    pub locked: bool,
    #[serde(default = "dir_default")]
    pub dir: f32,
}
fn dir_default() -> f32 {
    -1.0
}
impl Bone {
    pub fn new(
        name: &str,
        role: BoneRole,
        parent: Option<BoneId>,
        x: f32,
        y: f32,
        len: f32,
    ) -> Self {
        Bone {
            name: name.into(),
            role,
            parent,
            x,
            y,
            angle: 0.0,
            len,
            width: 0.0,
            visible: true,
            locked: false,
            dir: -1.0,
        }
    }
    pub fn tip(&self) -> (f32, f32) {
        (
            self.x + self.angle.sin() * self.len,
            self.y - self.angle.cos() * self.len,
        )
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Skeleton {
    pub bones: Vec<Bone>,
}
impl Default for Skeleton {
    fn default() -> Self {
        humanoid()
    }
}
impl Skeleton {
    pub fn find(&self, role: BoneRole) -> Option<BoneId> {
        self.bones.iter().position(|b| b.role == role)
    }
    pub fn bone(&self, role: BoneRole) -> Option<&Bone> {
        self.find(role).and_then(|i| self.bones.get(i))
    }
    pub fn pos(&self, role: BoneRole) -> Option<(f32, f32)> {
        self.bone(role).map(|b| (b.x, b.y))
    }
    pub fn world(&self, id: BoneId) -> (f32, f32) {
        let mut chain: Vec<BoneId> = Vec::new();
        let mut cur = Some(id);
        let mut guard = 0;
        while let Some(c) = cur {
            chain.push(c);
            cur = self.bones.get(c).and_then(|b| b.parent);
            guard += 1;
            if guard > 64 {
                break;
            }
        }
        chain.reverse();
        let Some(&root) = chain.first() else {
            return (0.0, 0.0);
        };
        let rb = &self.bones[root];
        let mut px = rb.x;
        let mut py = rb.y;
        let mut acc = 0.0f32;
        for w in chain.windows(2) {
            let parent = &self.bones[w[0]];
            let child = &self.bones[w[1]];
            acc += parent.angle;
            let ox = child.x - parent.x;
            let oy = child.y - parent.y;
            let (c, sn) = (acc.cos(), acc.sin());
            px += ox * c - oy * sn;
            py += ox * sn + oy * c;
        }
        (px, py)
    }
    pub fn set_world(&mut self, id: BoneId, wx: f32, wy: f32) {
        let parent = self.bones.get(id).and_then(|b| b.parent);
        let Some(pid) = parent else {
            if let Some(b) = self.bones.get_mut(id) {
                b.x = wx;
                b.y = wy;
            }
            return;
        };
        let pb = self.bones[pid].clone();
        let (phx, phy) = self.world(pid);
        let acc = self.world_angle(pid);
        let (c, sn) = (acc.cos(), acc.sin());
        let (dx, dy) = (wx - phx, wy - phy);
        let lx = dx * c + dy * sn;
        let ly = -dx * sn + dy * c;
        if let Some(b) = self.bones.get_mut(id) {
            b.x = pb.x + lx;
            b.y = pb.y + ly;
        }
    }
    pub fn world_angle(&self, id: BoneId) -> f32 {
        let mut sum = 0.0;
        let mut cur = Some(id);
        let mut guard = 0;
        while let Some(c) = cur {
            if let Some(b) = self.bones.get(c) {
                sum += b.angle;
                cur = b.parent;
            } else {
                break;
            }
            guard += 1;
            if guard > 64 {
                break;
            }
        }
        sum
    }
    pub fn add_child(&mut self, parent: BoneId, name: &str, role: BoneRole) -> BoneId {
        let plen = self.bones.get(parent).map(|b| b.len).unwrap_or(40.0);
        let mut b = Bone::new(name, role, Some(parent), 0.0, -plen, plen * 0.5);
        b.angle = 0.0;
        let id = self.bones.len();
        self.bones.push(b);
        id
    }
    pub fn remove(&mut self, id: BoneId) {
        if id >= self.bones.len() || id == 0 {
            return;
        }
        let parent = self.bones[id].parent;
        let kids: Vec<(usize, f32, f32)> = (0..self.bones.len())
            .filter(|&i| self.bones[i].parent == Some(id))
            .map(|i| {
                let (wx, wy) = self.world(i);
                (i, wx, wy)
            })
            .collect();
        for (i, _, _) in &kids {
            self.bones[*i].parent = parent;
        }
        self.bones.remove(id);
        for b in self.bones.iter_mut() {
            if let Some(p) = b.parent {
                if p > id {
                    b.parent = Some(p - 1);
                }
            }
        }
        for (i, wx, wy) in kids {
            let ni = if i > id { i - 1 } else { i };
            if ni < self.bones.len() {
                self.set_world(ni, wx, wy);
            }
        }
    }
    pub fn hit(&self, x: f32, y: f32, tol: f32) -> Option<BoneId> {
        let mut best: Option<(f32, BoneId)> = None;
        for (i, b) in self.bones.iter().enumerate() {
            if !b.visible || b.locked {
                continue;
            }
            let (ax, ay) = self.world(i);
            let (bx, by) = self.bone_tip_world(i);
            let d = dist_to_segment(x, y, ax, ay, bx, by);
            if d <= tol && best.map(|(bd, _)| d < bd).unwrap_or(true) {
                best = Some((d, i));
            }
        }
        best.map(|(_, i)| i)
    }
    pub fn bone_tip_world(&self, id: BoneId) -> (f32, f32) {
        let (x, y) = self.world(id);
        let Some(b) = self.bones.get(id) else {
            return (x, y);
        };
        let acc = self.world_angle(id);
        let (c, sn) = (acc.cos(), acc.sin());
        let (lx, ly) = (0.0, -b.len * b.dir);
        (x + lx * c - ly * sn, y + lx * sn + ly * c)
    }
    pub fn drag_subtree(&mut self, id: BoneId, dx: f32, dy: f32) {
        if let Some(b) = self.bones.get_mut(id) {
            if b.locked {
                return;
            }
            b.x += dx;
            b.y += dy;
        }
    }
    pub fn stats(&self) -> (usize, usize) {
        let visible = self.bones.iter().filter(|b| b.visible).count();
        (self.bones.len(), visible)
    }
}
fn dist_to_segment(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let vx = bx - ax;
    let vy = by - ay;
    let wx = px - ax;
    let wy = py - ay;
    let len2 = vx * vx + vy * vy;
    let t = if len2 <= 1e-6 {
        0.0
    } else {
        ((wx * vx + wy * vy) / len2).clamp(0.0, 1.0)
    };
    let cx = ax + vx * t;
    let cy = ay + vy * t;
    ((px - cx).powi(2) + (py - cy).powi(2)).sqrt()
}
pub fn humanoid() -> Skeleton {
    let mut bones: Vec<Bone> = Vec::new();
    fn push(
        bones: &mut Vec<Bone>,
        name: &str,
        role: BoneRole,
        parent: Option<BoneId>,
        x: f32,
        y: f32,
        len: f32,
        width: f32,
        dir: f32,
        angle: f32,
    ) {
        let mut b = Bone::new(name, role, parent, x, y, len);
        b.width = width;
        b.dir = dir;
        b.angle = angle;
        bones.push(b);
    }
    push(
        &mut bones,
        "root",
        BoneRole::Root,
        None,
        0.0,
        0.0,
        40.0,
        0.0,
        -1.0,
        0.0,
    );
    push(
        &mut bones,
        "pelvis",
        BoneRole::Pelvis,
        Some(0),
        0.0,
        -150.0,
        30.0,
        0.0,
        -1.0,
        0.0,
    );
    push(
        &mut bones,
        "torso",
        BoneRole::Torso,
        Some(1),
        0.0,
        -330.0,
        210.0,
        72.0,
        -1.0,
        0.0,
    );
    push(
        &mut bones,
        "neck",
        BoneRole::Neck,
        Some(2),
        0.0,
        -356.0,
        30.0,
        36.0,
        1.0,
        0.0,
    );
    push(
        &mut bones,
        "head",
        BoneRole::Head,
        Some(3),
        0.0,
        -470.0,
        150.0,
        150.0,
        1.0,
        0.0,
    );
    for (sx, sh_role, up_role, low_role, hand_role, sh_name, up_name, low_name, hand_name) in [
        (
            -60.0f32,
            BoneRole::ShoulderL,
            BoneRole::UpperArmL,
            BoneRole::LowerArmL,
            BoneRole::HandL,
            "bahu.L",
            "lengan_atas.L",
            "lengan_bawah.L",
            "tangan.L",
        ),
        (
            60.0,
            BoneRole::ShoulderR,
            BoneRole::UpperArmR,
            BoneRole::LowerArmR,
            BoneRole::HandR,
            "bahu.R",
            "lengan_atas.R",
            "lengan_bawah.R",
            "tangan.R",
        ),
    ] {
        let sh = bones.len();
        push(
            &mut bones,
            sh_name,
            sh_role,
            Some(2),
            sx,
            -318.0,
            8.0,
            0.0,
            -1.0,
            0.0,
        );
        let up = bones.len();
        push(
            &mut bones,
            up_name,
            up_role,
            Some(sh),
            sx,
            -318.0,
            46.0,
            24.0,
            -1.0,
            if sx < 0.0 {
                1.9 - std::f32::consts::FRAC_PI_2
            } else {
                1.35 - std::f32::consts::FRAC_PI_2
            },
        );
        let low = bones.len();
        push(
            &mut bones,
            low_name,
            low_role,
            Some(up),
            sx,
            -272.0,
            42.0,
            20.0,
            -1.0,
            if sx < 0.0 { 1.75 - 1.9 } else { 1.52 - 1.35 },
        );
        push(
            &mut bones,
            hand_name,
            hand_role,
            Some(low),
            sx,
            -230.0,
            14.0,
            14.0,
            -1.0,
            0.0,
        );
    }
    for (hx, th_role, sh_role, ft_role, th_name, sn_name, ft_name) in [
        (
            -26.0f32,
            BoneRole::ThighL,
            BoneRole::ShinL,
            BoneRole::FootL,
            "paha.L",
            "betis.L",
            "kaki.L",
        ),
        (
            26.0,
            BoneRole::ThighR,
            BoneRole::ShinR,
            BoneRole::FootR,
            "paha.R",
            "betis.R",
            "kaki.R",
        ),
    ] {
        let th = bones.len();
        push(
            &mut bones,
            th_name,
            th_role,
            Some(1),
            hx,
            -150.0,
            70.0,
            36.0,
            -1.0,
            0.0,
        );
        let sn = bones.len();
        push(
            &mut bones,
            sn_name,
            sh_role,
            Some(th),
            hx,
            -80.0,
            66.0,
            27.0,
            -1.0,
            0.0,
        );
        push(
            &mut bones,
            ft_name,
            ft_role,
            Some(sn),
            hx,
            -14.0,
            26.0,
            22.0,
            -1.0,
            0.0,
        );
    }
    Skeleton { bones }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkeletonPreset {
    pub name: String,
    pub skeleton: Skeleton,
}
impl SkeletonPreset {
    pub fn builtin() -> Vec<SkeletonPreset> {
        let mut tall = humanoid();
        for b in tall.bones.iter_mut() {
            match b.role {
                BoneRole::ThighL | BoneRole::ThighR => {
                    b.len = 86.0;
                }
                BoneRole::ShinL | BoneRole::ShinR => {
                    b.len = 80.0;
                }
                _ => {}
            }
        }
        let lift = 30.0;
        for b in tall.bones.iter_mut() {
            match b.role {
                BoneRole::Pelvis => b.y -= lift,
                BoneRole::Torso => b.y -= lift,
                BoneRole::Neck => b.y -= lift,
                BoneRole::Head => b.y -= lift,
                BoneRole::ShoulderL | BoneRole::ShoulderR => b.y -= lift,
                BoneRole::UpperArmL | BoneRole::UpperArmR => b.y -= lift,
                _ => {}
            }
        }
        vec![
            SkeletonPreset {
                name: "chibi standar".into(),
                skeleton: humanoid(),
            },
            SkeletonPreset {
                name: "tinggi".into(),
                skeleton: tall,
            },
        ]
    }
}
