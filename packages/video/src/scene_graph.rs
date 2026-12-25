use crate::scene_cover::find_shade_top;
use crate::scene_look::{Cover, PhotoBox, SceneLook, FRAME_HEIGHT, FRAME_WIDTH};

pub const WORDS_FILE: &str = "words.ass";
const PATHS: [(&str, &str); 4] = [("P", "Q"), ("1-P", "1-Q"), ("P", "1-Q"), ("1-P", "Q")];
const COLORS: &str = "out_color_matrix=bt709:out_range=tv";
const MOTION_ROOM: (u32, u32) = (27, 25);

fn build_still(seconds: usize) -> String {
    format!("settb=1/30,loop=loop=-1:size=1,setpts=N,trim=duration={seconds},fps=30")
}

fn build_motion(index: usize, (photo, seconds): (PhotoBox, usize)) -> String {
    let (across, down) = PATHS[index % PATHS.len()];
    let part = format!("(t/{seconds})");
    let across = across.replace('P', &part);
    let down = down.replace('Q', &part);
    let (width, height) = photo.size;
    format!(",crop={width}:{height}:x='(iw-ow)*({across})':y='(ih-oh)*({down})'")
}

fn build_photo(input: usize, index: usize, (photo, seconds): (PhotoBox, usize)) -> String {
    let (width, height) = photo.size;
    let (large, motion) = if photo.has_motion {
        let grow = |side: u32| side * MOTION_ROOM.0 / MOTION_ROOM.1;
        let motion = build_motion(index, (photo, seconds));
        ((grow(width), grow(height)), motion)
    } else {
        ((width, height), String::new())
    };
    let size = format!("{}:{}", large.0, large.1);
    let still = build_still(seconds);
    format!(
        "[{input}:v]scale={size}:force_original_aspect_ratio=increase:flags=lanczos:{COLORS},\
        format=yuv444p,crop={size},setsar=1,{still}{motion}[photo{index}];"
    )
}

fn build_layer(index: usize, (from, layer): (&str, &str), (left, top): (u32, u32)) -> String {
    let to = if layer == "cover" { "scene" } else { "base" };
    format!(
        "[{from}{index}][{layer}{index}]overlay={left}:{top}:format=yuv444:shortest=1[{to}{index}];"
    )
}

fn build_scene(input: usize, index: usize, (look, seconds): (&SceneLook, usize)) -> String {
    let still = build_still(seconds);
    let color = look.back.format_filter();
    let mut graph = format!(
        "color=c={color}:s={FRAME_WIDTH}x{FRAME_HEIGHT}:r=30,trim=end_frame=1,format=gbrp,\
        scale={COLORS},format=yuv444p,setsar=1,{still}[back{index}];"
    );
    let Some(photo) = look.photo else {
        return format!("{graph}[back{index}]null[scene{index}];");
    };
    graph.push_str(&build_photo(input, index, (photo, seconds)));
    graph.push_str(&build_layer(index, ("back", "photo"), photo.place));
    let Some(cover) = look.cover else {
        return format!("{graph}[base{index}]null[scene{index}];");
    };
    let (place, size) = match cover {
        Cover::Shade { words_top } => ((0, find_shade_top(words_top)), format!("{FRAME_WIDTH}:ih")),
        Cover::Corners => (photo.place, "iw:ih".to_string()),
    };
    let next = input + 1;
    let cover = format!("[{next}:v]scale={size}:{COLORS},format=yuva444p,setsar=1,{still}");
    let layer = build_layer(index, ("base", "cover"), place);
    format!("{graph}{cover}[cover{index}];{layer}")
}

pub fn list_files(looks: &[(SceneLook, usize)]) -> Vec<String> {
    let mut files = Vec::new();
    for (index, (look, _)) in looks.iter().enumerate() {
        files.extend(look.photo.map(|_| format!("photo-{index}.png")));
        files.extend(look.cover.map(|_| format!("cover-{index}.png")));
    }
    files
}

pub fn build_graph(looks: &[(SceneLook, usize)]) -> String {
    let (mut graph, mut names) = (String::new(), String::new());
    let mut input = 0;
    for (index, (look, seconds)) in looks.iter().enumerate() {
        graph.push_str(&build_scene(input, index, (look, *seconds)));
        names = format!("{names}[scene{index}]");
        input += usize::from(look.photo.is_some()) + usize::from(look.cover.is_some());
    }
    let count = looks.len();
    format!("{graph}{names}concat=n={count}:v=1[all];[all]ass={WORDS_FILE},format=yuv420p[out]")
}
