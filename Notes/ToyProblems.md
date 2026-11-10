# Use-Cases
 - The purpose of this is to come up with a small set of use cases for this language. This will simultaneously justify the utility of our language by showing where it can provide beneficial behaviors, as well as serve as a basis for some pseudocode.


## 1. Real-Time Semantic Gaussian Splatting
### a. Description of Task
 - This is the original use-case I presented for this problem. The goal is to take images and ECU data, and generate a volumetric scene representation in realtime. This splat scene, as well as the raw data we've acquired are dynamically updated such that far image captures, volumes, etc. are heirarchically cached to prevent memory overflow.

### b. Description of Data / Heirarchy
 - Input: 
    - RGB or Mono Images (required)
    - Depth Maps/Point Clouds (Optional)
    - GPS Data (Optional)
    - Acquisition Time (Optional)
    - IMU Data (Optional)
    - Altimeter Data (Optional/Derived from GPS)
    - Semantic Embeddings (Derived)
 - Output:
    - Rapidly updating Gaussian Splatting scene containing semantics
 - Data Relationships:
    - Images[Camera ID, Whitebalance, Focal Length, Aperature, ISO, Acquisition time, Image Embedding]
    - Camera[Camera ID, Vehicle ID, Resolution, Vehicle-to-camera reference frame transformation]
    - GPS[Vehicle ID, Lat/Lon, Acquisition time, Altitude, Acquisition time, Certainty/Error margin]
    - IMU[Vehicle ID, Translational Acceleration, Rotational Acceleration, Acquisition time, Certainty/Error margin, Heading]
    - Vehicle[Vehicle ID, Vehicle Position, Vehicle Direction, Make/Model]
    - Splat[Camera ID, Voxel Location, Opacity, Color, Rotation, Position, Object Embedding]
 
### c. Pseudocode:
```Python
World = World() # Existing Dataset of Splat Data

if velicle_ID != Null:
    Vehicle = Vehicle.GetVehicle(velicle_ID)
else:
    Vehicle = new Vehicle(hasIMU=True, hasGPS=True, hasIMU=True, hasAltimeter=True, CameraCount=True, ...)

if World.hasSplatsAt(Vehicle.Position):
    Splats = World.GetSplatsAt(Vehicle.Position)
else: 
    Splats = new Splats()

Data = Data(World, Vehicle, Splats)

While True && Vehicle.isRunning:
    # Get input frame from vehicle
    image = Vehicle.GetImage()
    depth = Vehicle.GetDepth()
    gps = Vehicle.GetGPS()
    imu = Vehicle.GetIMU()
    ...

    # Update Splats
    if Vehicle.shouldUpdateSplats(): # If scene/vehicle have significantly changed since prior update, update scene
        Data.Splats = Splats.Update(image, depth, gps, imu, altimeter, vehicle) # Use new images to update splat scene
        Data.LazyCacheUpdate() # Lazy low-cost update to storage heirarchy, VRAM, L3 Cache, DRAM, SWAP, HDD, world database. This would be the minimum change necessary to prevent memory overflow
    else:
        Data.ActiveCacheUpdate() # High-cost Cache Update - Use a variety of signals to update our Data object. For example, decide which images poses should be moved down a cache level based on more more complex processing, like rotation, scene coverage, embedding importance, etc.
        Data.Sort() # Tag or Sort newer images/data elements into categories based on similaritys (similar embeddings, similar IMU behavior, similar position)
        World.Publish(Data) # Update a global database of splats/images using our data
        World.SearchRelations() # Compare our current vehicle state to data that already exists in the world database. If there's useful data, move this data from world to Data.

# DATA DESCRIPTION (The main part we'd be defining in our language)
Class Data {
    Init(self, file) {
        self.Load(file)
    }

    init(self, attributes*) {
        for attribute in attributes:
            switch attribute:
                case "IMU":
                    self.load_IMU(attribute)
                case "GPS":
                    self.load_GPS(attribute)
                ...
                case _: # Default
                    self.load_Generic(attribute)
    }

    # INGEST TASKS
    load_IMU(self, imu) {
        ...
    }
    ...
    load_Generic(self, generic) {
        ...
    }

    # CACHING TASKS
    LazyCacheUpdate(self) {
        ...
    }
    ActiveCacheUpdate(self) {
        ...
    }
    Sort(self) {
        ...
    }
    SearchRelations(self) {
        ...
    }
    Publish(self) {
        ...
    }


    # DATA RELATIONSHIPS
    # TODO: Come up with a way of describing the relationships between data elements. Use database scheme as a base for this
}
```

## 2. Global Spatial and Contextual Clustering
### a. Description of task
 - Similar to the above, but subtracting the splatting task, and adding the task of clustering in-the-wild data based off of common attributes (image/video descriptions, embeddings, source, editing history, etc.). The purpose of this would be to find relationships between similar images and videos that are being posted to public endpoints (blogs, short form social media, long form social media, location reviews, etc.). The goal here would be to generate structure from randomly scraped image data to enable more complex searching, analysis, and training. Ex. if we wanted to say, create a large dataset of golden retriever puppies, we could first find text-image pairs which mention them, then search our embedding space for similar embedding-image pairs. 
 - For data, we would consider the types of information that appear in-the-wild. Things like text, images, hashtags, web domains, geotags, and metadata (whatever hasn't been removed for privacy) 
### b. Data Relationships:
 - TODO
### c. Pseudocode:
 - TODO
## 3. Multimodal Machine Learning Training
### a. Description of task
 - A subset of multimodal models are trained on not only text-text, and text-image pairs, but also on other data modalities, like image-imu, image-sound, etc. A problem in training this data sparsity. Scraping a few million text-image pairs is easy, scraping even a thousand imu-sound pairs is hard. Having a shared storage-format for all of these types would make it easier to train these models.
### b. Data Relationships:
 - TODO
### c. Pseudocode:
 - TODO