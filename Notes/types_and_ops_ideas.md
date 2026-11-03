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

These are the three predefined goals for project completion we need to define in the proposal.

- Minimum: only parses data, creating the many bidirection relations between them.
- Target: also handles transformations.
- Reach: storage, compression, transfer between devices.

Maybe the Target and Reach features need to be switched?
I (DR) don't know the typical order in which these things occur.
I'm guessing that the transformations on the data occur after parsing but before storing them.
