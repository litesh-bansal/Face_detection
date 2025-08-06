// A simple Node.js/Express server that now saves the uploaded file.

const express = require('express');
const cors = require('cors');
const fs = require('fs'); // Import the File System module
const path = require('path'); // Correctly import the Path module
const app = express();
const port = 3000;

// Create an 'uploads' directory if it doesn't exist
const uploadsDir = './uploads';
if (!fs.existsSync(uploadsDir)) {
    fs.mkdirSync(uploadsDir);
}

// Use CORS to allow requests from our static file server (running on port 8080)
app.use(cors());

// Use middleware to parse the raw image data from the request body.
app.use(express.raw({
  type: 'image/webp',
  limit: '10mb' // Set a limit for the file size
}));

// Define the /upload endpoint that accepts POST requests
app.post('/upload', (req, res) => {
  console.log('Received an upload request...');

  // The raw image data is in req.body
  if (req.body && req.body.length > 0) {
    const fileName = `upload_${Date.now()}.webp`;
    const filePath = path.join(uploadsDir, fileName);

    // Write the buffer to a file
    fs.writeFile(filePath, req.body, (err) => {
      if (err) {
        console.error('Error saving the file:', err);
        return res.status(500).json({
          status: 'error',
          message: 'Failed to save the file.'
        });
      }

      console.log(`Successfully received and saved file as ${fileName}`);
      // Send a success response back to the client
      res.status(200).json({
        status: 'success',
        message: 'File uploaded and saved successfully!',
        fileName: fileName
      });
    });
  } else {
    console.log('Upload request received, but no data was found.');
    // Send an error response if no data was received
    res.status(400).json({
      status: 'error',
      message: 'No file data received.'
    });
  }
});

// Start the server
app.listen(port, () => {
  console.log(`Dummy upload server listening at http://localhost:${port}`);
});