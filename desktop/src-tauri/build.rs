use std::{env, fs, path::PathBuf};

type Color = (u8, u8, u8);
const NAVY: Color = (12, 22, 36);
const NAVY_LIGHT: Color = (20, 36, 54);
const GOLD: Color = (244, 194, 54);
const WHITE: Color = (232, 239, 247);
const MUTED: Color = (112, 139, 163);

fn canvas(w: usize, h: usize, color: Color) -> Vec<Color> {
    vec![color; w * h]
}
fn put(p: &mut [Color], w: usize, h: usize, x: i32, y: i32, c: Color) {
    if x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h {
        p[y as usize * w + x as usize] = c;
    }
}
fn rect(p: &mut [Color], w: usize, h: usize, x: i32, y: i32, rw: i32, rh: i32, c: Color) {
    for yy in y..y + rh { for xx in x..x + rw { put(p, w, h, xx, yy, c); } }
}
fn line(p: &mut [Color], w: usize, h: usize, x1: i32, y1: i32, x2: i32, y2: i32, c: Color) {
    let dx = (x2 - x1).abs(); let sx = if x1 < x2 { 1 } else { -1 };
    let dy = -(y2 - y1).abs(); let sy = if y1 < y2 { 1 } else { -1 };
    let mut err = dx + dy; let (mut x, mut y) = (x1, y1);
    loop { put(p, w, h, x, y, c); if x == x2 && y == y2 { break; }
        let e2 = 2 * err; if e2 >= dy { err += dy; x += sx; } if e2 <= dx { err += dx; y += sy; }
    }
}
fn shield(p: &mut [Color], w: usize, h: usize, cx: i32, top: i32, s: i32) {
    let pts = [(cx,top),(cx+s*4/5,top+s/4),(cx+s*3/4,top+s*3/4),(cx,top+s),(cx-s*3/4,top+s*3/4),(cx-s*4/5,top+s/4)];
    for y in top..=top+s { for x in cx-s..=cx+s {
        let mut inside = false; let mut j = pts.len()-1;
        for i in 0..pts.len() {
            let (xi,yi)=pts[i]; let (xj,yj)=pts[j];
            if ((yi>y)!=(yj>y)) && (x < (xj-xi)*(y-yi)/(yj-yi+if yj==yi {1}else{0})+xi) { inside=!inside; }
            j=i;
        }
        if inside { put(p,w,h,x,y,GOLD); }
    }}
    let inner = [(cx,top+s/7),(cx+s*5/8,top+s/3),(cx+s*5/9,top+s*7/10),(cx,top+s*8/9),(cx-s*5/9,top+s*7/10),(cx-s*5/8,top+s/3)];
    for y in top..=top+s { for x in cx-s..=cx+s {
        let mut inside=false; let mut j=inner.len()-1;
        for i in 0..inner.len() { let (xi,yi)=inner[i]; let (xj,yj)=inner[j];
            if ((yi>y)!=(yj>y)) && (x < (xj-xi)*(y-yi)/(yj-yi+if yj==yi {1}else{0})+xi) {inside=!inside;} j=i;
        }
        if inside { put(p,w,h,x,y,NAVY); }
    }}
    // Minimal B monogram: a strong spine and two gold crossbars.
    let t=(s/8).max(2);
    rect(p,w,h,cx-s/3,top+s/3,t,s/2,GOLD);
    rect(p,w,h,cx-s/3,top+s/3,s/2,t,GOLD);
    rect(p,w,h,cx-s/3,top+s/2,s/2,t,GOLD);
    rect(p,w,h,cx-s/3,top+s*2/3,s/2,t,GOLD);
    rect(p,w,h,cx+s/9,top+s/3,t,s/6,GOLD);
    rect(p,w,h,cx+s/9,top+s/2,t,s/6,GOLD);
    rect(p,w,h,cx+s/9,top+s*2/3,t,s/6,GOLD);
}
fn glyph(ch: char) -> [u8;7] {
    match ch {
        'B'=>[30,17,17,30,17,17,30], 'O'=>[14,17,17,17,17,17,14],
        'R'=>[30,17,17,30,20,18,17], 'S'=>[15,16,16,14,1,1,30],
        'E'=>[31,16,16,30,16,16,31], 'C'=>[14,17,16,16,16,17,14],
        'A'=>[14,17,17,31,17,17,17], 'I'=>[31,4,4,4,4,4,31],
        'N'=>[17,25,25,21,19,19,17], ' '=>[0;7], _=>[0;7]
    }
}
fn text(p:&mut [Color],w:usize,h:usize,x:i32,y:i32,s:&str,scale:i32,c:Color) {
    let mut ox=x;
    for ch in s.chars() { let g=glyph(ch); for (yy,row) in g.iter().enumerate() {
        for xx in 0..5 { if row & (1 << (4-xx)) != 0 { rect(p,w,h,ox+xx*scale,y+yy as i32*scale,scale,scale,c); } }
    } ox += 6*scale; }
}
fn write_bmp(path:&PathBuf,w:usize,h:usize,p:&[Color]) {
    let stride=(w*3+3)&!3; let image_size=stride*h;
    let mut b=Vec::with_capacity(54+image_size);
    b.extend_from_slice(b"BM"); b.extend_from_slice(&((54+image_size) as u32).to_le_bytes());
    b.extend_from_slice(&[0;4]); b.extend_from_slice(&54u32.to_le_bytes());
    b.extend_from_slice(&40u32.to_le_bytes()); b.extend_from_slice(&(w as i32).to_le_bytes());
    b.extend_from_slice(&(h as i32).to_le_bytes()); b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&24u16.to_le_bytes()); b.extend_from_slice(&0u32.to_le_bytes());
    b.extend_from_slice(&(image_size as u32).to_le_bytes()); b.extend_from_slice(&[0;16]);
    for y in (0..h).rev() { for x in 0..w { let (r,g,bl)=p[y*w+x]; b.extend_from_slice(&[bl,g,r]); }
        while (b.len()-54)%stride != 0 { b.push(0); }
    }
    fs::write(path,b).expect("write installer bitmap");
}
fn write_ico(path:&PathBuf,p:&[Color]) {
    let mut dib=Vec::with_capacity(40+32*32*4+32*4);
    dib.extend_from_slice(&40u32.to_le_bytes()); dib.extend_from_slice(&32i32.to_le_bytes());
    dib.extend_from_slice(&64i32.to_le_bytes()); dib.extend_from_slice(&1u16.to_le_bytes());
    dib.extend_from_slice(&32u16.to_le_bytes()); dib.extend_from_slice(&0u32.to_le_bytes());
    dib.extend_from_slice(&(32u32*32*4).to_le_bytes()); dib.extend_from_slice(&[0;16]);
    for y in (0..32).rev() { for x in 0..32 { let (r,g,b)=p[y*32+x]; dib.extend_from_slice(&[b,g,r,255]); } }
    dib.extend(std::iter::repeat(0u8).take(32*4));
    let mut ico=Vec::with_capacity(22+dib.len()); ico.extend_from_slice(&[0,0,1,0,1,0]);
    ico.extend_from_slice(&[32,32,0,0]); ico.extend_from_slice(&1u16.to_le_bytes());
    ico.extend_from_slice(&32u16.to_le_bytes()); ico.extend_from_slice(&(dib.len() as u32).to_le_bytes());
    ico.extend_from_slice(&22u32.to_le_bytes()); ico.extend_from_slice(&dib);
    fs::write(path,ico).expect("write application icon");
}
fn main() {
    let manifest=PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("manifest dir"));
    let icons=manifest.join("icons"); fs::create_dir_all(&icons).expect("create icons directory");

    let mut app=canvas(32,32,NAVY); shield(&mut app,32,32,16,2,28);
    write_ico(&icons.join("icon.ico"),&app);

    // NSIS page header: restrained navy panel with the brand mark and gold rule.
    let mut header=canvas(150,57,NAVY);
    shield(&mut header,150,57,27,7,43);
    text(&mut header,150,57,58,13,"BOROSEC",2,WHITE);
    text(&mut header,150,57,60,34,"AI NANO",1,GOLD);
    rect(&mut header,150,57,5,54,140,2,GOLD);
    write_bmp(&icons.join("installer-header.bmp"),150,57,&header);

    // Welcome/finish artwork, designed at NSIS recommended 164 x 314 px.
    let mut side=canvas(164,314,NAVY);
    for y in 0..314 { let shade=(y as u16/18) as u8; rect(&mut side,164,314,0,y,164,1,(NAVY.0.saturating_add(shade/5),NAVY.1.saturating_add(shade/4),NAVY.2.saturating_add(shade/3))); }
    for i in 0..5 { line(&mut side,164,314,0,30+i*22,164,5+i*22,NAVY_LIGHT); }
    shield(&mut side,164,314,82,42,104);
    text(&mut side,164,314,23,181,"BOROSEC",3,WHITE);
    text(&mut side,164,314,47,210,"AI NANO",2,GOLD);
    rect(&mut side,164,314,28,244,108,2,GOLD);
    text(&mut side,164,314,31,263,"SMART SECURITY",1,MUTED);
    text(&mut side,164,314,38,278,"LOCAL FIRST",1,MUTED);
    write_bmp(&icons.join("installer-sidebar.bmp"),164,314,&side);

    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=TARGET");
    tauri_build::build();
}
