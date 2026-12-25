import Foundation
import Vision

// Minimum deployment: macOS 11.0

// Called from Rust via extern "C". Caller owns the returned pointer and must free it.
@_cdecl("vision_ocr_from_png_bytes")
public func visionOcrFromPngBytes(
    ptr: UnsafePointer<UInt8>,
    len: Int,
    outPtr: UnsafeMutablePointer<UnsafeMutablePointer<CChar>?>
) -> Int {
    let data = Data(bytes: ptr, count: len)
    guard
        let src = CGImageSourceCreateWithData(data as CFData, nil),
        let cgImage = CGImageSourceCreateImageAtIndex(src, 0, nil)
    else {
        outPtr.pointee = nil
        return 0
    }

    // `perform` is synchronous, so read the results straight off the request
    // afterwards. (Waiting on a semaphore signalled from the completion
    // handler would hang forever if `perform` throws without calling it.)
    let request = VNRecognizeTextRequest()
    request.recognitionLevel = .accurate
    request.usesLanguageCorrection = true
    request.recognitionLanguages = ["en-US"]

    let handler = VNImageRequestHandler(cgImage: cgImage, options: [:])
    try? handler.perform([request])

    let observations = (request.results as? [VNRecognizedTextObservation]) ?? []
    let lines = observations.compactMap { $0.topCandidates(1).first?.string }

    let joined = lines.joined(separator: "\n")
    // strdup allocates — Rust must call vision_ocr_free on the pointer
    outPtr.pointee = strdup(joined)
    return joined.utf8.count
}

@_cdecl("vision_ocr_free")
public func visionOcrFree(ptr: UnsafeMutablePointer<CChar>?) {
    guard let p = ptr else { return }
    free(p)
}
