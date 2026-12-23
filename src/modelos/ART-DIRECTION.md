# Digimon art direction

Use **Drimogemon 038** with **Cartoon 3D** enabled and **Detail 3/3** as the benchmark for surface detail. The right side of the local comparison image, `previas/Drimogemon-pelagem.png`, shows the target finish.

Inspect the turntable in `previas/Drimogemon-360.mp4`, open the local viewer in `Modelos.html` or review the [five reference angles](https://digimon-story.mtwildwood.net/digimon/drimogemon/).

## Before modeling

1. Look up the ID in [referencias.json](referencias.json). Start with images of the same species from *Digimon Story Time Stranger*. Inspect the silhouette from the front, side, back, top and bottom when those views are available. If the species is missing, consult the official illustration and retain the features specific to the PlayStation version.
2. Compare the curve of the back, muzzle position, body volume and paw placement. Check the length of the claws, ears and tail. Make sure the silhouette still reads at thumbnail size.
3. Use the supplied *Digimon World* material as the modeling base. Treat external images as visual references. Record the source and describe any adaptations.

## Finish

- **Anatomy.** Blend the chin, throat and corners of the mouth into the muzzle and chest. Attach each row of teeth to the appropriate jaw and check the blink animation.
- **Fur.** Follow the curvature of the body. Vary the length and width of the locks. Embed the roots in the surface and overlap the tips where the color or silhouette changes. Leave some broad, quiet areas between clusters.
- **Drimogemon.** Keep the soft violet back, low crest, temple and forehead locks, shoulder cutout, short cream fur and jaw tufts. NiseDrimogemon retains the spiral whiskers, red eyes and purple drill.
- **Materials.** Anchor fine brushstrokes to the surface. Use soft lighting bands and place highlights selectively. Give fur, skin, eyes, metal and claws distinct responses to light. Apply the same care to scales, feathers, plates and fabric on species without fur.
- **Scale.** Keep the model's height relative to the tamer in the scale view until an official measurement with an identifiable source becomes available.

## Review

Compare the previous and current versions with the same camera, pose and zoom. Rotate the model, open and close the mouth, and inspect the torso and limbs in motion. Watch for sliding textures or tips that disappear against the silhouette. Label which details are visible in the viewer and which have been verified in gameplay.

The [sculpt](nise.mjs), [articulation](cena.mjs) and [lighting](cartoon.mjs) modules define the look. Triangle counts can vary with the anatomy of each species.
