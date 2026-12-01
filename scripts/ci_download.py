from http.client import HTTPException
import time
from urllib.error import HTTPError


def retry_download(read):
    for delay in (1, 2, 4, 0):
        try:
            return read()
        except HTTPError as error:
            if delay == 0 or not (error.code in (408, 425, 429, 618) or 500 <= error.code <= 599):
                raise
            error.close()
        except HTTPException as error:
            if delay == 0:
                raise OSError(str(error)) from error
        except OSError:
            if delay == 0:
                raise
        time.sleep(delay)
