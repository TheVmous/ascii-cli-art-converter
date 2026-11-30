ascii art converter that takes images (maybe just png for now) and spits out the ascii art version of it

so like one use coudl be like this:

acac example.png

[whatever ascii art there is]

1. get the img
  - easy, got it throughh clap.rs, then grab the buffer or smth from image.rs?
  - need to turn the img into readable data (like a vector or something of pixel vals)
  - input: filename
  - output: a mutable and easily interactable struct representing the inputted image
  2. [i know i need to do somehting with sobel edge detection and all that]
  - certain characters show more light than others: @ than ~ or .
  - somehow get these characters' and the original's gradients to correspond
  - input: aforementioned struct
  - output: another struct but instead of RGB (?) values, we have ascii symbols
  3. save and spit out