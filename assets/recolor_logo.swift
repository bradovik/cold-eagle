import AppKit
import Foundation

// Crops ONLY the upper eagle emblem from the original uploaded PNG,
// converts the white background to true transparency, and remaps
// the blue-gray facets into Claude (Anthropic) terracotta orange tones
// while preserving the exact original proportions and anti-aliasing.

let inputPath = "/Users/commander/.gemini/antigravity/brain/3c4985df-2e1e-4f6c-afdd-63c21f723e07/.user_uploaded/media_1798151897283_a76d3b18.png"
let outputPath = "assets/logo.png"

guard let srcImage = NSImage(contentsOfFile: inputPath),
      let tiff = srcImage.tiffRepresentation,
      let srcRep = NSBitmapImageRep(data: tiff) else {
    fputs("Erro: não foi possível abrir a imagem original.\n", stderr)
    exit(1)
}

let w = srcRep.pixelsWide
let h = srcRep.pixelsHigh

// The eagle emblem occupies the upper ~72% of the image; text is in the bottom ~28%.
let cropMaxY = Int(Double(h) * 0.72)

// Find tight bounding box of the eagle pixels (anything non-white & non-transparent)
var minX = w, minY = cropMaxY, maxX = 0, maxY = 0
for y in 0..<cropMaxY {
    for x in 0..<w {
        guard let c = srcRep.colorAt(x: x, y: y)?.usingColorSpace(.sRGB) else { continue }
        let a = c.alphaComponent
        let lum = 0.299 * c.redComponent + 0.587 * c.greenComponent + 0.114 * c.blueComponent
        if a > 0.05 && lum < 0.96 {
            if x < minX { minX = x }
            if x > maxX { maxX = x }
            if y < minY { minY = y }
            if y > maxY { maxY = y }
        }
    }
}

guard minX < maxX && minY < maxY else {
    fputs("Erro: não foi possível detectar os pixels da águia.\n", stderr)
    exit(1)
}

let pad = 6
let outW = (maxX - minX + 1) + pad * 2
let outH = (maxY - minY + 1) + pad * 2

guard let outRep = NSBitmapImageRep(
    bitmapDataPlanes: nil,
    pixelsWide: outW,
    pixelsHigh: outH,
    bitsPerSample: 8,
    samplesPerPixel: 4,
    hasAlpha: true,
    isPlanar: false,
    colorSpaceName: .deviceRGB,
    bytesPerRow: 0,
    bitsPerPixel: 0
) else {
    fputs("Erro ao criar bitmap RGBA.\n", stderr)
    exit(1)
}

// Claude (Anthropic) terracotta palette stops (dark -> mid -> highlight)
// Dark facet:  #A64D30 (0.651, 0.302, 0.188)
// Mid facet:   #D97757 (0.851, 0.467, 0.341)
// Light facet: #F2C4AF (0.949, 0.769, 0.686)
func lerp(_ a: CGFloat, _ b: CGFloat, _ t: CGFloat) -> CGFloat {
    a + (b - a) * t
}

for y in 0..<outH {
    for x in 0..<outW {
        let sx = minX + x - pad
        let sy = minY + y - pad
        if sx < 0 || sx >= w || sy < 0 || sy >= cropMaxY {
            outRep.setColor(NSColor(calibratedRed: 0, green: 0, blue: 0, alpha: 0), atX: x, y: y)
            continue
        }
        guard let c = srcRep.colorAt(x: sx, y: sy)?.usingColorSpace(.sRGB) else {
            outRep.setColor(NSColor(calibratedRed: 0, green: 0, blue: 0, alpha: 0), atX: x, y: y)
            continue
        }

        let origA = c.alphaComponent
        let lum = 0.299 * c.redComponent + 0.587 * c.greenComponent + 0.114 * c.blueComponent

        // Pure white or transparent background -> fully transparent
        if origA < 0.03 || lum > 0.97 {
            outRep.setColor(NSColor(calibratedRed: 0, green: 0, blue: 0, alpha: 0), atX: x, y: y)
            continue
        }

        // Map original blue-gray luminance (~0.38 dark body, ~0.58 wings, ~0.82 light head)
        // into Claude's terracotta stops while keeping anti-aliased edge alpha smooth
        let edgeAlpha: CGFloat = lum > 0.88 ? max(0.0, min(1.0, (0.97 - lum) / 0.09)) : 1.0
        let finalA = origA * edgeAlpha

        let tNorm = max(0.0, min(1.0, (lum - 0.36) / (0.84 - 0.36)))
        let (r, g, b): (CGFloat, CGFloat, CGFloat)
        if tNorm < 0.5 {
            let t = tNorm * 2.0
            r = lerp(0.651, 0.851, t)
            g = lerp(0.302, 0.467, t)
            b = lerp(0.188, 0.341, t)
        } else {
            let t = (tNorm - 0.5) * 2.0
            r = lerp(0.851, 0.949, t)
            g = lerp(0.467, 0.769, t)
            b = lerp(0.341, 0.686, t)
        }

        outRep.setColor(
            NSColor(calibratedRed: r, green: g, blue: b, alpha: finalA),
            atX: x,
            y: y
        )
    }
}

guard let pngData = outRep.representation(using: .png, properties: [:]) else {
    fputs("Erro ao gerar PNG.\n", stderr)
    exit(1)
}

try pngData.write(to: URL(fileURLWithPath: outputPath))
print("Logo original recortada e recolorida salva em \(outputPath) (\(outW)x\(outH))")
