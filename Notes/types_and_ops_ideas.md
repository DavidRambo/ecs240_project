# Notes from DR (11/2/26)
# Ideas for Data Types and Operations

These are organized by feature/requirement as laid out in Joseph's "CVNotes" file.

## Bidirectional Relationships

The description of "a bi-directional relationship between the images, as well as between our processed data formats" suggests a reference system.
Let's take a single image as an example.
To what could it need to be related?

- the preceding and following image in its stream (or will this be inferred by its position in the contiguous data sequence?)
- other simultaneous images
- sensor data

## Processing image and sensing data

I think this requires representing both the resulting data and the operations.
For the processing operations, we could do:

- functions
- generators
- iterators
- scatter-gather arrays for chunking the data streams into structured asynchonous operations

## Compression and Storage

"represent the process of compressing old images, as well as the compute-cost associated with decompressing those images once they've been stored on a storage drive"

The example of reusing images for specific events implies a labeling/categorizing system.
Is this what was meant by "tags" when we first discussed the idea?

# Minimum, Target, Reach

These are the three predefined goals for project completion we need to define in the proposal.myt

- Minimum: only parses data, creating the many bidirection relations between them.
- Target: also handles transformations.
- Reach: storage, compression, transfer between devices.

Maybe the Target and Reach features need to be switched?
I (DR) don't know the typical order in which these things occur.
I'm guessing that the transformations on the data occur after parsing but before storing them.

# NOTES FROM JL (11/3/26)
## Regarding bidirectionality of relationships
 - this is motivated by an idea I had of using sparse attention masks for long-term sequential images to find long-term relationships
 - some examples: 
     - Say I have an ML model which computes an embedding (some vector which conceptually represents the image content). Being able to reverse that and efficiently search for embedding from other images with a certain level of similarity allows me to find similar relationships in past data. This is a bidirectional many to many, we find embedding(s) from an image, and images from an embedding.
     - Say I have an image I want to compress using a lossless PNG algorithm for longer-term storage. If I then want to decompress it to have an explicit representation, it may be important to have some idea of how much space the decompressed image will take up and how much time it will take to decompress.
 - I also think while this concept exists in other database languages, any kind of customization (like for embedding for example) requires explicit representation. Doing it for images, or ML data more generally may be both novel and useful. As another more general example, if you have some idea of how big your decompressed data and inference-only model will be in memory, you can use this to dynamically select a batch size while running inference

## Processing data
 - Could pass in 1 or two generic functions to handle data transformation
 - Could fall back on numpy operations
 - Could fall back on openCV operations
 - Could implement some custom operations, and leave the transformation part as more of a  proof-of-concept


## Compression and Storage
 - I'm not tied to one idea here. At a baseline, we could just offer explicit compression/decompression of data and data streams. As above, we also have the option of going the custom route if there's time

## Minimum, Target, Reach
 - Minimum - Offers basic graph structure for organizing relationships between various data structures - Keeps data as generic, or basic json-esque formatting
 - Target - Handles user-defined transformations
 - Reach - Offers custom domain-oriented transformations. Provides dynamic handling of data during training-time, test, and inference-time


# NOTES FROM JL (11/11/26)

## Updates to Minimum, Target, and Reach goals
 - Minimum - Design a database language for CV applications which, at minimum, enables sorting of the data and lazy vs exhaustive search
 - Target - Design a database language for CV applications which uses sorted data to allow the user to define at query time how deep of a search they want to provide by specifying a maximum return size, maximum return similarity, and/or maximum retrieval cost.
 - Reach - Design a database language for machine learning datasets which can does the above, but also implements tiered caching to maximize cache-hit in time-sensitive tasks


 - Unstructured data types - no sorting
 - structured data types - sorting based on closed set of criteria
 - blob sorting - no sorting, or some strucured data type which acts as a proxy for the blob's content, which could be used for