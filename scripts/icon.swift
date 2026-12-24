// Makes assets/soliddraw-icon.png from a picture of the icon on black:
//   swift scripts/icon.swift <picture> assets/soliddraw-icon.png
// The black around the tile becomes transparent, with a soft edge, and the tile is centred.
import AppKit

let src = NSBitmapImageRep(data: try! Data(contentsOf: URL(fileURLWithPath: CommandLine.arguments[1])))!.cgImage!
let (w, h) = (src.width, src.height)
let cs = CGColorSpace(name: CGColorSpace.sRGB)!
let c = CGContext(data: nil, width: w, height: h, bitsPerComponent: 8, bytesPerRow: w * 4, space: cs, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
c.draw(src, in: CGRect(x: 0, y: 0, width: w, height: h))
let px = c.data!.bindMemory(to: UInt8.self, capacity: w * h * 4)
func light(_ i: Int) -> Int { Int(max(px[i * 4], px[i * 4 + 1], px[i * 4 + 2])) }

// black connected to the corners; `depth` = steps from it into the tile
var depth = [Int](repeating: Int.max, count: w * h)
var ring = [0, w - 1, (h - 1) * w, h * w - 1]
for i in ring { depth[i] = 0 }
func around(_ i: Int) -> [Int] {
    let (x, y) = (i % w, i / w)
    return [x > 0 ? i - 1 : -1, x < w - 1 ? i + 1 : -1, y > 0 ? i - w : -1, y < h - 1 ? i + w : -1].filter { $0 >= 0 }
}
var k = 0
while k < ring.count {
    for j in around(ring[k]) where depth[j] == Int.max && light(j) < 24 { depth[j] = 0; ring.append(j) }
    k += 1
}
let edge = 4
k = 0
while k < ring.count {
    let i = ring[k]; k += 1
    if depth[i] < edge { for j in around(i) where depth[j] == Int.max { depth[j] = depth[i] + 1; ring.append(j) } }
}
// an edge pixel is the tile's colour (taken a few steps further in) mixed with black
let old = Array(UnsafeBufferPointer(start: px, count: w * h * 4))
var (x0, x1, y0, y1) = (w, 0, h, 0)
for i in 0..<w * h {
    if depth[i] == 0 { for n in 0..<4 { px[i * 4 + n] = 0 }; continue }
    (x0, x1, y0, y1) = (min(x0, i % w), max(x1, i % w), min(y0, i / w), max(y1, i / w))
    guard depth[i] < edge else { continue }
    let (x, y) = (i % w, i / w)
    var inside = i
    search: for r in 1...8 {
        for (dx, dy) in [(r, 0), (-r, 0), (0, r), (0, -r), (r, r), (-r, r), (r, -r), (-r, -r)] {
            let (u, v) = (x + dx, y + dy)
            if u >= 0, u < w, v >= 0, v < h, depth[v * w + u] >= edge { inside = v * w + u; break search }
        }
    }
    let full = Int(max(old[inside * 4], old[inside * 4 + 1], old[inside * 4 + 2]))
    let a = min(255, light(i) * 255 / max(full, 1))
    for n in 0..<3 { px[i * 4 + n] = UInt8(Int(old[inside * 4 + n]) * a / 255) }
    px[i * 4 + 3] = UInt8(a)
}
let n = 1024
let out = CGContext(data: nil, width: n, height: n, bitsPerComponent: 8, bytesPerRow: 0, space: cs, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
out.interpolationQuality = .high
let s = CGFloat(n) / CGFloat(w)
let (mx, my) = (CGFloat(x0 + x1 + 1) / 2, CGFloat(h) - CGFloat(y0 + y1 + 1) / 2)
out.draw(c.makeImage()!, in: CGRect(x: CGFloat(n) / 2 - mx * s, y: CGFloat(n) / 2 - my * s, width: CGFloat(w) * s, height: CGFloat(h) * s))
print("tile", x0, y0, x1, y1)
try! NSBitmapImageRep(cgImage: out.makeImage()!).representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: CommandLine.arguments[2]))
