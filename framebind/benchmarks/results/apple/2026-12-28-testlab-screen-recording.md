# Secrets while an iPhone's screen is recorded, 2026-12-28

Does iOS tell an app that its screen is recorded, and does Framebind then keep the app's secrets out of the film ([D-IOS-25](../../../docs/decisions.md#d-ios-25))? Two iPhones on Firebase Test Lab.

**Result.** iOS told of every recording that ran, by the app itself (ReplayKit) on both phones and from Control Centre on the SE. No film held a secret. In the frames that ReplayKit hands to the app itself, 4 captures of 30 held **one frame each** with a secret in it, within 50 ms of the masked frame's commit. The control, an app that hides nothing, showed its secrets in every frame.

| | iPhone 16 Pro, iOS 18.3 | iPhone SE (third generation), iOS 26.3 |
| --- | --- | --- |
| Runs | two | one |
| iOS told of ReplayKit's captures and films | every one | every one |
| ... of a recording from Control Centre | **not tested** (below) | 3 of 3 |
| iOS's word, before the first captured frame | 34 to 89 ms | 31 to 46 ms |
| From that word to the masked frame's commit | 0 to 8 ms | 0 to 6 ms |
| ReplayKit's frames, secrets hidden | 17 captures, 4,844 frames: **1 frame** with a secret | 13 captures, 4,025 frames: **3 frames** with a secret |
| ReplayKit's films, secrets hidden | 3 films, 632 frames: none | 2 films, 450 frames: none |
| Control Centre's film, started in front of the user | not tested | 442 frames: none |
| Control Centre's film, started under the cover | not tested | 746 frames: none |
| Control (`CaptureHiding::Nothing`), ReplayKit | 3 captures and 1 film: a secret in every frame | 2 captures and 1 film: a secret in every frame |
| The end of a capture told after | 29 to 51 ms | 28 to 61 ms |

## How it was asked

A page in the gallery's place held four made-up secrets, each in one bright colour, and one green line that nothing marks: a revealed password, a marked box, sensitive text and a canvas with a sensitive code. The app counted the colours in every frame ReplayKit gave and in every frame of a film; the UI test counted them on the screen. The limits came from the page itself, seen with the password masked and shown. The app first counted pictures and a film of its own with known content, right on both phones.

- **ReplayKit's captures** (`startCapture`) and **films** (`startRecording`) hold the app's own content only. Control Centre's film holds the whole phone and was read back from Photos.
- **Test Lab's own run** is not reported as a capture on either phone, and Test Lab makes no film on iOS 18 and later. A screenshot is no capture either.
- The build is commit `5ff67993c` with the lab's page and scene delegate, release, LLVM. It is from before [D-IOS-26](../../../docs/decisions.md#d-ios-26), which draws a new layer's picture again. The lab's code is not in the repository.

## The one frame

| Phone | Capture | iOS's word | Masked frame committed | The frame with a secret |
| --- | --- | --- | --- | --- |
| SE | the first, begun under the system's question | 855 ms | 856 ms | 901 ms, the first frame |
| SE | under Control Centre | 81 ms | 85 ms | 132 ms; the first frame, at 114 ms, held none |
| SE | under Control Centre | 83 ms | 86 ms | 134 ms; the first frame, at 117 ms, held none |
| 16 Pro, second run | in front of the user | 55 ms | 58 ms | 106 ms, the first frame |

- Times are from the app's call to ReplayKit. Each of these frames is 45 to 48 ms after the commit; every later frame was clean.
- **Only a part of the secrets was in it** where that was kept: about two thirds of their colour in the SE's first one and about a third of the box's and the code's in the 16 Pro's. In the SE's second one the text and the code were not there. Why such a frame comes after a masked one was not looked into.
- The two under Control Centre were not on the screen: the privacy cover was over the page. **ReplayKit's frames do not have the cover**, which is a window of its own.
- The first run of the 16 Pro had none in 13 captures, its second one in 4. So "none" for the films is what these runs saw and no proof for each film.

## What else the phones showed

- **On the screen no secret was seen in any capture,** and what nothing marks stayed. After it the marked things were back and the password stayed masked.
- **The eye revealed nothing** when it was pressed during a capture (one press on each phone).
- **Under the cover:** once the scene was active again the cover went after 4 to 14 ms. After the system's question it went 346 to 372 ms after iOS's word, before the wait's limit of one second.
- **`CaptureHiding::App`:** the screen showed the cover alone. ReplayKit's frames showed the page under it, with the secrets hidden (213 frames on the 16 Pro, 207 on the SE).
- **A capture begun while the app is in the background** is refused by ReplayKit (error -5803). With the state set by hand there, the page came back masked.
- **The app started while a recording ran** (SE, Control Centre): iOS said "captured", and no frame of the film that shows the page holds a secret (below).

## A false alarm

The SE's run ended with "LOOK AT THE FAULTS (1)": the film of the recording that ran before the app started was said to show a secret for 9.27 s. It did not. The film shows the Home screen before the app is there, and icons have the same colours: its first frame counts as "sensitive text" and "code" with hardly any blue and no green line. The stretches with those colours (0.00 to 7.15 s and 9.37 to 10.65 s) and the stretches with the page's green line (7.38 to 9.32 s and 10.77 to 17.73 s) do not overlap: **none of the 383 frames that show that line holds a secret's colour.** The test started the app twice by mistake, which is why there are two stretches.

The test now counts a secret's colour only beside the green line, or where the marked box, the text and the code show together without it. That can miss a frame with one or two secrets and no green line, such as a page half drawn as the app opens. The changed count ran on ReplayKit's film in the 16 Pro's second run, not yet on a film from Control Centre.

## What is not known

- **Control Centre's recording on the 16 Pro.** Its button is not in Control Centre there by default. The first run found it in the gallery of controls and could not press it, which ended that run before its verdict. The second run added it, but the test then found no place on the screen to press, so nothing was recorded.
- AirPlay, a cable to a screen, QuickTime over the cable, calls that share the screen, and iPhone Mirroring.
- The control for a film from Control Centre: no app that hides nothing was filmed that way. That the count reads such a film is known from the green line, which it found.
- VoiceOver, the keyboard in a recording, a share sheet under `CaptureHiding::App`.
- iOS versions other than these two.
