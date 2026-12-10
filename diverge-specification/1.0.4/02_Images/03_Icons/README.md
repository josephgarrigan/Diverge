---
summary: 'An image holds at most three icons, each exactly one file of its /.diverge with a fixed name: icon.svg, icon-512.png and icon-64.png; each file is at most 1048576 bytes and is a valid image of the kind and the size its name states.'
files:
  which: diverge-sdk-rs/src/shared/containers/icon/which.rs
  valid: diverge-sdk-rs/src/shared/containers/icon/valid.rs
---

An image holds at most three **icons**. Each icon is exactly one file
in the directory `.diverge` at the root of the image's filesystem,
beside the [document](../02_Document/). This section defines the three
files and what makes each a valid icon. The frame a provider's server
sends for an icon is defined by
[Icon](../../01_Provider/10_Shared/03_Icon/) of the Provider part.

## The three icons

| Icon | Path | The file is |
|------|------|-------------|
| SVG | `/.diverge/icon.svg` | an SVG image |
| 512 | `/.diverge/icon-512.png` | a PNG image, exactly 512 pixels wide and exactly 512 pixels high |
| 64 | `/.diverge/icon-64.png` | a PNG image, exactly 64 pixels wide and exactly 64 pixels high |

- **The name is fixed.** The file name of each icon is exactly the
  name stated above, compared byte for byte. No other name is an
  icon's. The document names no icon.
- **Each is optional.** An image holds any of the three, all of them,
  or none. An image holds an icon when a regular file of that name is
  in its `/.diverge`.
- **Each that is held is valid.** A file an image holds under an
  icon's name is a valid icon of that kind, as this section states.
  An image that holds under an icon's name a file that is not a valid
  icon of that kind, or a file over the limit, does not conform.

## The size

- **The limit.** An icon's file is at most `1048576` bytes long,
  which is 2 to the power 20. The length is the number of bytes of
  the file as the image's filesystem holds it.
- **Each by itself.** The limit bounds each file by itself. It is not
  a limit on the three together.
- **Exactly the limit.** A file of exactly `1048576` bytes is within
  the limit. A file of `1048577` bytes or more is over it.

## A valid SVG icon

A file is a valid SVG icon when every one of the following holds.

1. **UTF-8.** The bytes of the file are UTF-8.
2. **Well-formed XML.** The text is exactly one well-formed XML
   document.
3. **No document type declaration.** The document has no document
   type declaration, whatever the declaration states.
4. **The outermost element.** The outermost element of the document
   has the local name `svg` and is in the namespace
   `http://www.w3.org/2000/svg`.
5. **No script.** No element of the document, in whatever namespace,
   has the local name `script`, compared without regard to ASCII
   case.
6. **No event handler.** No attribute of any element has a name whose
   first two characters are `on`, compared without regard to ASCII
   case.

Nothing further is required of an SVG icon: not what the image draws,
and not what it refers to.

## A valid PNG icon

A file is a valid PNG icon of a stated side, `512` or `64`, when
every one of the following holds.

1. **A PNG image.** The file begins with the PNG signature, and the
   first chunk after the signature is the image header.
2. **The size.** The width the header states is exactly the side, and
   the height the header states is exactly the side.
3. **It decodes.** Every chunk of the file up to the end of the data
   of the image's first frame is well-formed, the checksum of each is
   correct, and the image data inflates to exactly the pixels the
   header states.

Nothing further is required of a PNG icon: not what the image shows,
not its colour type, not its bit depth, and not any byte after the
data of its first frame.

The three icons and their names are defined by `diverge-sdk-rs/src/shared/containers/icon/which.rs`:

```rust
{{ which }}
```

What a valid icon is, is defined by `diverge-sdk-rs/src/shared/containers/icon/valid.rs`:

```rust
{{ valid }}
```
