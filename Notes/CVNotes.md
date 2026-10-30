# Langsplat-Auto Background
## Motivations:
 - Most autonomous driving ML models either directly output driving commands (pedal position, steering angle, etc.) as the prediction from computer vision inputs, or they will use simple 2D or 3D bounding boxes to determine the locations of a static set of classes. That is, they may detect pedestians, other vehicles, lane lines, signage, and other domain-specific object, but lack any inherent understanding of unrelated classes (furniture, indoor objects, etc.)
 - The project I'm working on seeks to generate a constantly updating 3D map of the environment around the vehicle which implicitly represents the concepts associated with the objects in the scene using a shared vision-language embedding space.
 - The theory is that generating this embedding space will enable existing or future models to infer the correct action in a wider variety of scenes

## Tech Stack:
 - We plan to use off-the-shelf 360 cameras to obtain a constant stream of overlapping images. These images will be paired with on-camera Gyro sensors, as well as on-vehicle ECU data obtained from the existing on-vehicle sensors, such as GPS, IMU, and Radar.
 - This data will enable acquisition of a variety of data (absolute depth maps, semantic segmentation maps, CLIP embeddings, and camera extrinsics/intrinsics) which will be then used to generate the 3D scene.
 - The explicit representation will be dense volumetrics in the form of 4D Gaussian splatting scenes.
 - The implicit representation will apply CLIP or similar VLM embeddings to the explicit 4D scene.

## Problem description:
 - We plan to use a collection of 1 to 4 on-vehicle GPUs to build this representation in realtime (or near realtime).
 - Computer vision models are compute- and memory-intensive. 4D Gaussian Splatting scenes are also memory expensive. The explicit uncompressed image buffers are also expensive to compress and/or encode. As such, any optimizations in the data acquisition pipeline will be highly beneficial for getting this project from post-processing to real-time.
 - Additionally, creating a bi-directional relationship between the images, as well as between our processed data formats (embeddings, camera extrinsic/intrinsics, segmentations, 4D gaussians) will allow us to effectively find long-term relationships within the scene. For example, if we notice that the car in front of us consistently applies heavy braking near stoplights, this may allow us to automatically learn that we should extend our following distance when approaching intersections.

## Proposed Solution:
 - My proposal for solving this is to design a language which at a high level, describes how raw image and positional sensing data is being processed and stored, as well as the bidirectional relationship between all the types of data which are being stored. 
 - Ex. We might be able to represent the process of compressing old images, as well as the compute-cost associated with decompressing those images once they've been stored on a storage drive, such that we can later make a decision about whether it's worth it to decompress that image and move it back to working memory so that we can re-use it at a later time (ex. the image came from the drive *to* a restaurant, and based on our vehicle location, we want to decompress it for the drive *back* from the restaurant)