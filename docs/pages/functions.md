# ricemath-sections

**Languages:** [Rust](https://github.com/ricemath/ricemath-sections/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sections/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sections/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sections/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sections/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-sections/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sections/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-sections/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#vb)

## In plain words

`ricemath-sections` is a library that measures the shape of a cross section. A cross section is the flat face that you see when you cut a beam, a pipe or a bar straight across. The library tells you the area of that face, where its middle is, and how well the shape resists bending and twisting. An engineer, a maker or a student uses these numbers to choose a beam size or to check a part. For example, you give it a pipe with an outside width of 100 mm and a wall of 5 mm. It returns the area, the position of the middle, and the numbers that say how stiff the pipe is in bending. The library only does geometry. It has no table of standard beams, no design rules and no units. You must check your own design.

## Words to know

- **Cross section:** the flat face that you see when you cut an object straight across.
- **Centroid:** the balance point of a cross section. It is the middle of the area.
- **Second moment of area:** a number that tells how well a shape resists bending. A tall shape has a larger number than a flat shape of the same area. People also call it the moment of inertia.
- **Product of inertia:** a number that tells how lopsided a shape is. It is 0 for a shape that is symmetric about the axes.
- **Principal axes:** the two perpendicular directions in which the second moment is largest and smallest.
- **Radius of gyration:** a length that tells how far the area is spread from an axis.
- **Section modulus (elastic):** the second moment divided by the distance to the outer edge. It tells how much bending the shape can take before the outer edge reaches a given stress.
- **Plastic section modulus:** a section modulus for a beam that has yielded all the way through.
- **Plastic neutral axis:** the line that splits the area into two equal halves.
- **Torsion constant:** a number that tells how well a shape resists twisting. It is not the polar moment.
- **Shear centre:** the point where a sideways load causes no twist.
- **Warping constant:** a number that tells how much a thin open shape bends out of its plane when it twists.
- **Thin-wall:** a shape whose wall is much thinner than the other sizes. Thin-wall formulas are only close for such shapes.
- **Flange and web:** in an I, channel or T shape, the flanges are the wide plates. The web is the plate that joins them.
- **Fillet:** a rounded inside corner.
- **Radian:** a unit of angle. 180 degrees is about 3.14159 radians.
- **Composite section:** a shape made of several parts, for example a steel beam with a concrete slab.
- **f32 and f64:** two number types of the computer. `f64` is more exact. `f32` is smaller.
- **Unit:** the library has no units. Use one length unit for all inputs. Then the area is in unit^2, the moduli are in unit^3 and the second moments are in unit^4. Angles are in radians.

## Shared items

### Shape::section

**In plain words:** Gives all the section numbers of a shape that you made. Use it when you want the area, the centroid, the moments and the moduli.

**Inputs:**
- The shape. You call it on a value such as a `Rectangle` or an `IShape`.

**Result:** A `Section`: a record of the area, the centroid, the second moments, the section moduli and more. The area uses unit^2, the moduli unit^3, the moments unit^4. Some plastic fields are `None` when this crate has no closed form for the shape.

**It fails when:** It fails with `OutOfRange` when a result is not a finite number, or is too small for the number type (for example, very large or very small sizes in `f32`).

**Method:** Each shape type uses its own closed formula, then a shared step fills the derived fields (principal moments, radii, moduli).

## Basic shapes

### Rectangle::new

**In plain words:** Makes a solid rectangle. Use it for a plank, a bar or a slab.

**Inputs:**
- `width`: the size along x; a length. It must be a finite number greater than 0.
- `height`: the size along y; a length. It must be a finite number greater than 0.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: width, height).

**Method:** It checks the inputs and stores them.

### Rectangle::width

**In plain words:** Tells you the width that the shape stores. Use it to check a shape that you made.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The width, in the length unit that you used.

**It fails when:** It never fails.

**Method:** It returns the stored value.

### Rectangle::height

**In plain words:** Tells you the height that the shape stores. Use it to check a shape that you made.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The height, in the length unit that you used.

**It fails when:** It never fails.

**Method:** It returns the stored value.

### Circle::new

**In plain words:** Makes a solid round bar. Use it for a rod or a shaft.

**Inputs:**
- `diameter`: the width of the circle; a length. It must be a finite number greater than 0.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: diameter).

**Method:** It checks the input and stores it.

### Circle::diameter

**In plain words:** Tells you the diameter that the shape stores. Use it to check a shape that you made.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The diameter, in the length unit that you used.

**It fails when:** It never fails.

**Method:** It returns the stored value.

### HollowCircle::new

**In plain words:** Makes a round pipe. Use it when you know the outer diameter and the wall.

**Inputs:**
- `diameter`: the outer width; a length. It must be a finite number greater than 0.
- `thickness`: the wall; a length. It must be a finite number greater than 0.
- `thickness` must be less than half of `diameter`.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: diameter, thickness). Also fails when `thickness` is not less than half of `diameter`.

**Method:** It checks the inputs and stores them.

### HollowCircle::diameter

**In plain words:** Tells you the outer diameter that the shape stores. Use it to check a shape that you made.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The outer diameter, in the length unit that you used.

**It fails when:** It never fails.

**Method:** It returns the stored value.

### HollowCircle::thickness

**In plain words:** Tells you the wall thickness that the shape stores. Use it to check a shape that you made.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The wall thickness, in the length unit that you used.

**It fails when:** It never fails.

**Method:** It returns the stored value.

## Hollow boxes and ellipses

### HollowRectangle::new

**In plain words:** Makes a rectangular tube with sharp corners. Use it for a box beam.

**Inputs:**
- `width`: the outer size along x; a length. It must be a finite number greater than 0.
- `height`: the outer size along y; a length. It must be a finite number greater than 0.
- `thickness`: the wall; a length. It must be a finite number greater than 0.
- `thickness` must be less than half of `width` and less than half of `height`.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: width, height, thickness). Also fails when the wall is not less than half of the width or half of the height.

**Method:** It checks the inputs and stores them.

### HollowRectangle::rounded

**In plain words:** Makes a rectangular tube with round outer corners. Use it for a square or rectangular tube from a mill.

**Inputs:**
- `width`: the outer size along x; a length. It must be a finite number greater than 0.
- `height`: the outer size along y; a length. It must be a finite number greater than 0.
- `thickness`: the wall; a length. It must be a finite number greater than 0.
- `outer_radius`: the radius of the outer corners; a length. It must be a finite number greater than 0.
- `outer_radius` must be greater than `thickness` and less than half of `width` and half of `height`.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: width, height, thickness, outer_radius). Also fails when `outer_radius` is not greater than `thickness`, or not less than half of both outer sizes.

**Method:** It checks the inputs and stores them. The inner corner radius is `outer_radius - thickness`.

### Ellipse::new

**In plain words:** Makes a solid oval. Use it for an oval bar.

**Inputs:**
- `width`: the full size along x; a length. It must be a finite number greater than 0.
- `height`: the full size along y; a length. It must be a finite number greater than 0.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: width, height).

**Method:** It checks the inputs and stores them.

### HollowEllipse::new

**In plain words:** Makes an oval tube. Use it when you know the outer and the inner oval sizes.

**Inputs:**
- `width`: the outer size along x; a length. It must be a finite number greater than 0.
- `height`: the outer size along y; a length. It must be a finite number greater than 0.
- `inner_width`: the inner size along x; less than `width`; a length. It must be a finite number greater than 0.
- `inner_height`: the inner size along y; less than `height`; a length. It must be a finite number greater than 0.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: width, height, inner_width, inner_height). Also fails when an inner size is not less than its outer size.

**Method:** It checks the inputs and stores them.

## Straight-edged shapes

### Triangle::new

**In plain words:** Makes a triangle. Use it for a gusset or a wedge.

**Inputs:**
- `base`: the bottom edge; a length. It must be a finite number greater than 0.
- `height`: the height; a length. It must be a finite number greater than 0.
- `apex_offset`: the sideways position of the top point; any finite number.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: base, height). Also fails when `apex_offset` is NaN or infinite.

**Method:** It checks the inputs and stores them.

### Trapezoid::new

**In plain words:** Makes a trapezoid with two parallel edges. Use it for a sloped bank or a tapered bar.

**Inputs:**
- `bottom_width`: the bottom edge; a length. It must be a finite number greater than 0.
- `top_width`: the top edge; a length. It must be a finite number greater than 0.
- `height`: the height; a length. It must be a finite number greater than 0.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: bottom_width, top_width, height).

**Method:** It checks the inputs and stores them.

### RegularPolygon::new

**In plain words:** Makes a shape with equal sides and equal angles, such as a hexagon. Use it for a hex bar or a nut.

**Inputs:**
- `sides`: the number of sides, a whole number of 3 or more.
- `circumradius`: the distance from the middle to a corner; a length. It must be a finite number greater than 0.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: sides, circumradius). Also fails when `sides` is less than 3.

**Method:** It checks the inputs and stores them. For a large side count it uses closed forms.

## Circular parts

### CircularSector::new

**In plain words:** Makes a pie slice of a disc. Use it for a wedge of a round part.

**Inputs:**
- `radius`: the radius; a length. It must be a finite number greater than 0.
- `half_angle`: half of the opening angle, in radians; greater than 0 and not more than pi.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: radius, half_angle). Also fails when `half_angle` is not greater than 0 or is greater than pi.

**Method:** It checks the inputs and stores them.

### CircularSector::annular

**In plain words:** Makes a pie slice with the middle cut out. Use it for a part of a ring.

**Inputs:**
- `radius`: the outer radius; a length. It must be a finite number greater than 0.
- `half_angle`: half of the opening angle, in radians; greater than 0 and not more than pi.
- `inner_radius`: the radius of the cut-out; greater than 0 and less than `radius`.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: radius, half_angle, inner_radius). Also fails when `inner_radius` is not greater than 0 and less than `radius`.

**Method:** It checks the inputs and removes the inner sector.

### CircularSector::inner_radius

**In plain words:** Tells you the inner radius that the shape stores. Use it to check a shape that you made.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The inner radius, in the length unit that you used.

**It fails when:** It never fails.

**Method:** It returns the stored value.

### CircularSector::radius

**In plain words:** Tells you the radius that the shape stores. Use it to check a shape that you made.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The radius, in the length unit that you used.

**It fails when:** It never fails.

**Method:** It returns the stored value.

### CircularSector::half_angle

**In plain words:** Tells you the half angle that the shape stores. Use it to check a shape that you made.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The half angle, in the length unit that you used. It is in radians.

**It fails when:** It never fails.

**Method:** It returns the stored value.

### Semicircle::new

**In plain words:** Makes a half disc. Use it for half of a round bar.

**Inputs:**
- `diameter`: the width of the full circle; a length. It must be a finite number greater than 0.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: diameter).

**Method:** It checks the input and stores it.

### Semicircle::diameter

**In plain words:** Tells you the diameter that the shape stores. Use it to check a shape that you made.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The diameter, in the length unit that you used.

**It fails when:** It never fails.

**Method:** It returns the stored value.

### CircularSegment::new

**In plain words:** Makes the cap of a disc that a straight cut leaves. Use it for the filled part of a part-full pipe.

**Inputs:**
- `radius`: the radius; a length. It must be a finite number greater than 0.
- `half_angle`: half of the angle that the cut spans, in radians; greater than 0 and not more than pi.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: radius, half_angle). Also fails when `half_angle` is not greater than 0 or is greater than pi.

**Method:** It checks the inputs and stores them. The section step uses strip quadrature.

### CircularSegment::radius

**In plain words:** Tells you the radius that the shape stores. Use it to check a shape that you made.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The radius, in the length unit that you used.

**It fails when:** It never fails.

**Method:** It returns the stored value.

### CircularSegment::half_angle

**In plain words:** Tells you the half angle that the shape stores. Use it to check a shape that you made.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The half angle, in the length unit that you used. It is in radians.

**It fails when:** It never fails.

**Method:** It returns the stored value.

## I, channel, tee, angle and Z shapes

### IShape::new

**In plain words:** Makes an I beam whose top and bottom flanges can differ. Use it for a built-up girder.

**Inputs:**
- `depth`: the total height; a length. It must be a finite number greater than 0.
- `top_width`: the top flange width; a length. It must be a finite number greater than 0.
- `top_thickness`: the top flange thickness; a length. It must be a finite number greater than 0.
- `bottom_width`: the bottom flange width; a length. It must be a finite number greater than 0.
- `bottom_thickness`: the bottom flange thickness; a length. It must be a finite number greater than 0.
- `web_thickness`: the web thickness; a length. It must be a finite number greater than 0.
- The two flange thicknesses together must be less than `depth`, and `web_thickness` must be less than each flange width.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: depth, top_width, top_thickness, bottom_width, bottom_thickness, web_thickness). Also fails when the flanges together are not less than `depth`, or when `web_thickness` is not less than a flange width.

**Method:** It checks the inputs and stores them.

### IShape::symmetric

**In plain words:** Makes an I beam with two equal flanges. Use it for a rolled I beam with sharp corners.

**Inputs:**
- `depth`: the total height, with both flanges; a length. It must be a finite number greater than 0.
- `flange_width`: the width of the flange, with the web; a length. It must be a finite number greater than 0.
- `flange_thickness`: the thickness of a flange; less than half of `depth`; a length. It must be a finite number greater than 0.
- `web_thickness`: the thickness of the web; less than `flange_width`; a length. It must be a finite number greater than 0.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flange_thickness` is not less than half of `depth`, or when `web_thickness` is not less than `flange_width`.

**Method:** It checks the inputs and stores them.

### IShape::symmetric_filleted

**In plain words:** Makes an equal-flange I beam with rounded inside corners. Use it for a rolled I beam from a mill.

**Inputs:**
- `depth`: the total height, with both flanges; a length. It must be a finite number greater than 0.
- `flange_width`: the width of the flange, with the web; a length. It must be a finite number greater than 0.
- `flange_thickness`: the thickness of a flange; less than half of `depth`; a length. It must be a finite number greater than 0.
- `web_thickness`: the thickness of the web; less than `flange_width`; a length. It must be a finite number greater than 0.
- `root_radius`: the radius of the four inside corners; a length. It must be a finite number greater than 0. It must also satisfy `2*r < depth - 2*flange_thickness` and `2*r < flange_width - web_thickness`.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness, root_radius). Also fails when `root_radius` is too large for the web and the flanges.

**Method:** It checks the inputs. Each fillet adds a square of side r and removes a quarter disc.

### IShape::root_radius

**In plain words:** Tells you the root radius of the fillets that the shape stores. Use it to check a shape that you made.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The root radius of the fillets, in the length unit that you used.

**It fails when:** It never fails.

**Method:** It returns the stored value.

### IShape::depth

**In plain words:** Tells you the total depth that the shape stores. Use it to check a shape that you made.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The total depth, in the length unit that you used.

**It fails when:** It never fails.

**Method:** It returns the stored value.

### IShape::top_width

**In plain words:** Tells you the top flange width that the shape stores. Use it to check a shape that you made.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The top flange width, in the length unit that you used.

**It fails when:** It never fails.

**Method:** It returns the stored value.

### IShape::top_thickness

**In plain words:** Tells you the top flange thickness that the shape stores. Use it to check a shape that you made.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The top flange thickness, in the length unit that you used.

**It fails when:** It never fails.

**Method:** It returns the stored value.

### IShape::bottom_width

**In plain words:** Tells you the bottom flange width that the shape stores. Use it to check a shape that you made.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The bottom flange width, in the length unit that you used.

**It fails when:** It never fails.

**Method:** It returns the stored value.

### IShape::bottom_thickness

**In plain words:** Tells you the bottom flange thickness that the shape stores. Use it to check a shape that you made.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The bottom flange thickness, in the length unit that you used.

**It fails when:** It never fails.

**Method:** It returns the stored value.

### IShape::web_thickness

**In plain words:** Tells you the web thickness that the shape stores. Use it to check a shape that you made.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The web thickness, in the length unit that you used.

**It fails when:** It never fails.

**Method:** It returns the stored value.

### IShape::shear_centre_y

**In plain words:** Tells you the height of the shear centre above the bottom face. Use it when a sideways load must cause no twist.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The distance from the bottom face to the shear centre, in your length unit.

**It fails when:** It never fails.

**Method:** It uses the thin-wall midline model with the two flange stiffnesses.

### IShape::warping_constant

**In plain words:** Tells you how strongly the I beam resists out-of-plane bending when it twists. Use it for a lateral buckling check.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The warping constant, in unit^6.

**It fails when:** It never fails.

**Method:** It uses the thin-wall midline model.

### Channel::new

**In plain words:** Makes a C-shaped channel with two flanges on one side of the web. Use it for a purlin or a rail.

**Inputs:**
- `depth`: the total height, with both flanges; a length. It must be a finite number greater than 0.
- `flange_width`: the width of the flange, with the web; a length. It must be a finite number greater than 0.
- `flange_thickness`: the thickness of a flange; less than half of `depth`; a length. It must be a finite number greater than 0.
- `web_thickness`: the thickness of the web; less than `flange_width`; a length. It must be a finite number greater than 0.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flange_thickness` is not less than half of `depth`, or when `web_thickness` is not less than `flange_width`.

**Method:** It checks the inputs and stores them.

### Channel::shear_centre_x

**In plain words:** Tells you where the shear centre of a channel lies. It is outside the web, so a load through the web makes the channel twist.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The distance of the shear centre from the web face, in your length unit.

**It fails when:** It never fails.

**Method:** It uses the thin-wall midline model.

### Channel::warping_constant

**In plain words:** Tells you how strongly the channel resists out-of-plane bending when it twists.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The warping constant, in unit^6.

**It fails when:** It never fails.

**Method:** It uses the thin-wall midline model.

### Tee::new

**In plain words:** Makes a T shape: one flange on top of a stem. Use it for a cut beam or a rib.

**Inputs:**
- `depth`: the total height, with both flanges; a length. It must be a finite number greater than 0.
- `flange_width`: the width of the flange, with the web; a length. It must be a finite number greater than 0.
- `flange_thickness`: the thickness of a flange; less than `depth`; a length. It must be a finite number greater than 0.
- `web_thickness`: the thickness of the web; less than `flange_width`; a length. It must be a finite number greater than 0.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flange_thickness` is not less than `depth`, or when `web_thickness` is not less than `flange_width`.

**Method:** It checks the inputs and stores them. The depth includes the flange.

### Tee::shear_centre_y

**In plain words:** Tells you the height of the shear centre of a T shape.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The distance of the shear centre from the stem end, in your length unit.

**It fails when:** It never fails.

**Method:** It uses the thin-wall midline model.

### Angle::new

**In plain words:** Makes an L-shaped angle with two legs that can differ. Use it for an angle iron.

**Inputs:**
- `leg_x`: the length of the leg along x, with the corner; a length. It must be a finite number greater than 0.
- `leg_y`: the length of the leg along y, with the corner; a length. It must be a finite number greater than 0.
- `thickness`: the thickness of both legs; less than both legs; a length. It must be a finite number greater than 0.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: leg_x, leg_y, thickness). Also fails when `thickness` is not less than `leg_x` or `leg_y`.

**Method:** It checks the inputs and stores them.

### Angle::equal

**In plain words:** Makes an L-shaped angle with two equal legs.

**Inputs:**
- `leg`: the length of each leg, with the corner; a length. It must be a finite number greater than 0.
- `thickness`: the thickness; less than `leg`; a length. It must be a finite number greater than 0.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: leg, thickness). Also fails when `thickness` is not less than `leg`.

**Method:** It checks the inputs and stores them.

### Angle::leg_x

**In plain words:** Tells you the leg length along x that the shape stores. Use it to check a shape that you made.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The leg length along x, in the length unit that you used.

**It fails when:** It never fails.

**Method:** It returns the stored value.

### Angle::leg_y

**In plain words:** Tells you the leg length along y that the shape stores. Use it to check a shape that you made.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The leg length along y, in the length unit that you used.

**It fails when:** It never fails.

**Method:** It returns the stored value.

### Angle::thickness

**In plain words:** Tells you the thickness that the shape stores. Use it to check a shape that you made.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The thickness, in the length unit that you used.

**It fails when:** It never fails.

**Method:** It returns the stored value.

### Angle::shear_centre

**In plain words:** Tells you where the shear centre of an angle lies. It lies at the corner point, half a thickness from each outer face.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** Two numbers `[x, y]`, in your length unit.

**It fails when:** It never fails.

**Method:** It uses the thin-wall midline model.

### ZShape::new

**In plain words:** Makes a Z shape: two flanges that point to opposite sides of the web. Use it for a Z purlin.

**Inputs:**
- `depth`: the total height, with both flanges; a length. It must be a finite number greater than 0.
- `flange_width`: the width of the flange, with the web; a length. It must be a finite number greater than 0.
- `flange_thickness`: the thickness of a flange; less than half of `depth`; a length. It must be a finite number greater than 0.
- `web_thickness`: the thickness of the web; less than `flange_width`; a length. It must be a finite number greater than 0.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flange_thickness` is not less than half of `depth`, or when `web_thickness` is not less than `flange_width`.

**Method:** It checks the inputs and stores them.

### ZShape::depth

**In plain words:** Tells you the total depth that the shape stores. Use it to check a shape that you made.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The total depth, in the length unit that you used.

**It fails when:** It never fails.

**Method:** It returns the stored value.

### ZShape::flange_width

**In plain words:** Tells you the flange width that the shape stores. Use it to check a shape that you made.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The flange width, in the length unit that you used.

**It fails when:** It never fails.

**Method:** It returns the stored value.

### ZShape::flange_thickness

**In plain words:** Tells you the flange thickness that the shape stores. Use it to check a shape that you made.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The flange thickness, in the length unit that you used.

**It fails when:** It never fails.

**Method:** It returns the stored value.

### ZShape::web_thickness

**In plain words:** Tells you the web thickness that the shape stores. Use it to check a shape that you made.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The web thickness, in the length unit that you used.

**It fails when:** It never fails.

**Method:** It returns the stored value.

### ZShape::shear_centre

**In plain words:** Tells you where the shear centre of a Z shape lies.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** Two numbers `[x, y]`, in your length unit.

**It fails when:** It never fails.

**Method:** It uses the thin-wall midline model.

### ZShape::warping_constant

**In plain words:** Tells you how strongly the Z shape resists out-of-plane bending when it twists.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The warping constant, in unit^6.

**It fails when:** It never fails.

**Method:** It uses the thin-wall midline model.

## Polygons and composite sections

### polygon

**In plain words:** Gives the section numbers of any flat shape that you describe by its corner points. Use it when no standard shape fits.

**Inputs:**
- `vertices`: a list of at least 3 corner points `[x, y]`, in one length unit. List them in order along the edge. Either direction is allowed. The last point joins to the first point by itself. Each coordinate must be finite.

**Result:** A `Section`: a record of the area, the centroid, the second moments, the section moduli and more. The area uses unit^2, the moduli unit^3, the moments unit^4. The plastic fields are `None`.

**It fails when:** There are fewer than 3 points (`TooFewVertices`), a coordinate is NaN or infinite (`InvalidInput`), the area is 0 (`ZeroArea`), or a result is out of range (`OutOfRange`). The library does not check that the edges cross.

**Method:** It applies Green's theorem to the edges.

### polygon_plastic

**In plain words:** Gives the plastic section moduli and the two lines that split the area into equal halves. Use it when you design for full yield of the section.

**Inputs:**
- `vertices`: a list of at least 3 corner points `[x, y]`, in one length unit. List them in order along the edge. Either direction is allowed. The last point joins to the first point by itself. Each coordinate must be finite.

**Result:** A `Plastic` record: `zpx` and `zpy` (unit^3) and the equal-area lines `x_pna` and `y_pna` (unit).

**It fails when:** There are fewer than 3 points (`TooFewVertices`), a coordinate is NaN or infinite (`InvalidInput`), the area is 0 (`ZeroArea`), or a result is out of range (`OutOfRange`).

**Method:** It finds the equal-area lines, then takes the moment of each half about them.

### Composite::new

**In plain words:** Starts an empty composite section. Use it before you add the parts of a built-up shape.

**Inputs:**
- None.

**Result:** An empty `Composite`.

**It fails when:** It never fails. Asking for `section` before you add a part gives `ZeroArea`.

**Method:** It sets all sums to 0.

### Composite::add

**In plain words:** Adds one part to a composite section, in a place that you choose. Use it once for each part. Give a hole a weight of -1.

**Inputs:**
- `part`: the `Section` of the part.
- `dx`, `dy`: how far the part moves along x and y, in your length unit; finite.
- `angle`: the turn of the part, in radians, counterclockwise; finite.
- `weight`: 1 for solid, -1 for a hole, or a ratio for a different material; finite and not 0.

**Result:** Nothing. The part is added to the sum.

**It fails when:** `dx`, `dy` or `angle` is NaN or infinite, or `weight` is NaN, infinite or 0 (`InvalidInput`). A refused part changes nothing.

**Method:** It moves the part, then adds its weighted area and moments to the sums.

### Composite::section

**In plain words:** Gives the section numbers of all parts together.

**Inputs:**
- None. You call it on a `Composite`.

**Result:** A `Section`: a record of the area, the centroid, the second moments, the section moduli and more. The area uses unit^2, the moduli unit^3, the moments unit^4.

**It fails when:** There is no part, or the weighted area is not greater than 0 (`ZeroArea`); or a result is out of range, or the centroid is outside the box of the parts (`OutOfRange`).

**Method:** It sums the weighted areas and moments, then uses the parallel-axis rule about the new centroid.

## Moments and axes

### shift

**In plain words:** Moves second moments from the centroid to a parallel axis. Use it when you need the moment about an axis that is not through the centroid.

**Inputs:**
- `m`: a `Moments` record with `ixx`, `iyy` and `ixy`, in unit^4. Use finite numbers.
- `area`: the area of the shape, in unit^2.
- `dx`, `dy`: the distance between the new axes and the centroid, in your length unit.

**Result:** A `Moments` record about the new axes.

**It fails when:** It does not check its inputs. A NaN or infinite input gives a NaN or infinite field.

**Method:** It applies the parallel-axis rule: add area times the distance squared.

### rotate

**In plain words:** Turns the axes by an angle and gives the new second moments. Use it when your load is not along the axes of the shape.

**Inputs:**
- `m`: a `Moments` record with `ixx`, `iyy` and `ixy`, in unit^4. Use finite numbers.
- `angle`: the turn of the axes, in radians, counterclockwise.

**Result:** A `Moments` record about the turned axes.

**It fails when:** It does not check its inputs. A NaN or infinite input gives a NaN or infinite field.

**Method:** It applies the tensor rotation formulas.

### principal

**In plain words:** Finds the largest and smallest second moments and the angle of the largest. Use it to find the weak and the strong direction of a shape.

**Inputs:**
- `m`: a `Moments` record with `ixx`, `iyy` and `ixy`, in unit^4. Use finite numbers.

**Result:** A `Principal` record: `i1` (larger), `i2` (smaller) and `theta`, the angle in radians from the x axis to the axis of `i1`, in (-pi/2, pi/2].

**It fails when:** It does not check its inputs. A NaN or infinite input gives a NaN or infinite field.

**Method:** It solves the eigenvalue problem of the 2 by 2 moment tensor.

## Torsion constants

### torsion_circle

**In plain words:** Tells you how well a solid round bar resists twisting.

**Inputs:**
- `diameter`: the width of the bar; a length. It must be a finite number greater than 0.

**Result:** The the torsion constant, in unit^4.

**It fails when:** `diameter` is not a finite number greater than 0 (`InvalidInput`), or the result is out of range (`OutOfRange`).

**Method:** It uses the exact formula for a circle.

### torsion_hollow_circle

**In plain words:** Tells you how well a round pipe resists twisting.

**Inputs:**
- `diameter`: the outer width; a length. It must be a finite number greater than 0.
- `thickness`: the wall; less than half of `diameter`; a length. It must be a finite number greater than 0.

**Result:** The the torsion constant, in unit^4.

**It fails when:** An input is not a finite number greater than 0, or `thickness` is not less than half of `diameter` (`InvalidInput`), or the result is out of range (`OutOfRange`).

**Method:** It uses the exact formula for a ring.

### torsion_ellipse

**In plain words:** Tells you how well a solid oval bar resists twisting.

**Inputs:**
- `width`: the full size along x; a length. It must be a finite number greater than 0.
- `height`: the full size along y; a length. It must be a finite number greater than 0.

**Result:** The the torsion constant, in unit^4.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`), or the result is out of range (`OutOfRange`).

**Method:** It uses the exact formula for an ellipse.

### torsion_equilateral_triangle

**In plain words:** Tells you how well a bar with an equal-sided triangle section resists twisting.

**Inputs:**
- `side`: the length of one side; a length. It must be a finite number greater than 0.

**Result:** The the torsion constant, in unit^4.

**It fails when:** `side` is not a finite number greater than 0 (`InvalidInput`), or the result is out of range (`OutOfRange`).

**Method:** It uses the exact formula for an equilateral triangle.

### torsion_rectangle

**In plain words:** Tells you how well a solid rectangular bar resists twisting.

**Inputs:**
- `width`: one side; a length. It must be a finite number greater than 0.
- `height`: the other side; a length. It must be a finite number greater than 0.

**Result:** The the torsion constant, in unit^4.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`), or the result is out of range (`OutOfRange`).

**Method:** It sums an exact series.

### torsion_thin_wall_closed

**In plain words:** Tells you how well a thin closed tube of any shape resists twisting. Use it for a box or a hull that is not round.

**Inputs:**
- `enclosed_area`: the area inside the wall midline, in unit^2; finite and greater than 0.
- `segments`: a list of `[length, thickness]` pairs for the wall pieces, in your length unit. The list must not be empty. Each number is finite and greater than 0.

**Result:** The the torsion constant, in unit^4.

**It fails when:** `enclosed_area` is not finite and greater than 0, or `segments` is empty or holds a bad number (`InvalidInput`), or the result is not finite or is 0 (`OutOfRange`). The library does not check that the wall is thin or closed.

**Method:** It uses the Bredt formula: 4 times the area squared, divided by the sum of length over thickness.

### torsion_thin_wall_open_approx

**In plain words:** Gives a close value for how well a thin open section resists twisting. Use it for an angle, a channel or an I shape made of thin strips.

**Inputs:**
- `segments`: a list of `[length, thickness]` pairs for the strips, in your length unit. The list must not be empty. Each number is finite and greater than 0.

**Result:** The the torsion constant, in unit^4.

**It fails when:** `segments` is empty or holds a bad number (`InvalidInput`), or the result is not finite or is 0 (`OutOfRange`). The library does not check that the strips are thin.

**Method:** It sums length times thickness cubed over all strips, then divides by 3.

## Batch

### polygon_batch

**In plain words:** Computes many polygons that have the same number of corners in one call. Use it when you have thousands of shapes.

**Inputs:**
- `x`, `y`: the corner coordinates of all polygons. Corner i of polygon k is at place `i * polygons + k`.
- `polygons`: the number of polygons.
- `out`: a list of `polygons` result slots that the call fills.

**Result:** The call fills `out`. Each slot holds the same `Section` that `polygon` gives, or its error.

**It fails when:** The lists have wrong lengths, or `x.len()` is not a multiple of `polygons` (`BatchError`). Nothing is written then. A slot holds the error of its own polygon.

**Method:** It runs the same steps as `polygon` for each slot, and gives the same bits.

### rectangle_batch

**In plain words:** Computes many solid rectangles in one call.

**Inputs:**
- `width`, `height`: the sizes of the rectangles, in your length unit.
- `out`: a list of result slots, one for each rectangle.

**Result:** The call fills `out`. Each slot holds the same `Section` that a `Rectangle` gives, or its error.

**It fails when:** `height` or `out` has a different length from `width` (`BatchError`). Nothing is written then. A slot holds the error of its own rectangle.

**Method:** It runs the same steps as `Rectangle`, and gives the same bits.

### batch_kernel

**In plain words:** Tells you which code path the batch functions use in this build.

**Inputs:**
- None.

**Result:** A text: `scalar`, `x86-64-v3 avx2` or `aarch64 neon`. Without the `simd` feature it is always `scalar`.

**It fails when:** It never fails.

**Method:** It returns the name of the kernel that was chosen at build time.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sections/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sections/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
