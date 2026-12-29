# FPA Adin

Admin Application for **FPA Management** system.

## Docker

The **Dockerfile** file configures a admin appliction for use in the **FPA Management** system.

To create the Docker image for the project, run:

```bash
docker build -f Dockerfile -t fpa-management/fpa-admin .
```

To run the image with a volatile application:

```bash
docker run --rm  fpa-management/fpa-admin
```

To run the image with a persistent application:

```bash
docker run --name fpa-management-admin fpa-management/fpa-admin
docker start fpa-management-admin
docker stop fpa-management-admin
```
