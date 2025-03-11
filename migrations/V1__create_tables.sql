-- Create machine_type enum
DO
$$
    BEGIN
        IF NOT EXISTS (SELECT 1 FROM pg_type WHERE typname = 'machine_type') THEN
            CREATE TYPE machine_type AS ENUM ('dryer','washer');
        END IF;
    END
$$;

-- Create mode_type enum
DO
$$
    BEGIN
        IF NOT EXISTS (SELECT 1 FROM pg_type WHERE typname = 'mode_type') THEN
            CREATE TYPE mode_type AS ENUM ('pressStart','running','idle', 'unknown');
        END IF;
    END
$$;

-- Create settings type
DO
$$
    BEGIN
        IF NOT EXISTS (SELECT 1 FROM pg_type WHERE typname = 'machine_settings') THEN
            CREATE TYPE machine_settings AS
            (
                soil       text,
                cycle      text,
                washerTemp text,
                dryerTemp  text
            );
        END IF;
    END
$$;

CREATE TABLE IF NOT EXISTS reshall
(
    time               timestamptz  NOT NULL DEFAULT now(),
    opaqueId           uuid         NOT NULL,
    locationId         uuid         NOT NULL,
    roomId             varchar(11)  NOT NULL,
    nfcId              uuid         NOT NULL,
    qrCodeId           varchar(5)   NOT NULL,
    licensePlate       varchar(7)   NOT NULL,
    stickerNumber      smallint     NOT NULL,
    type               machine_type NOT NULL,

    doorClosed         BOOL         NOT NULL,
    available          BOOL         NOT NULL,
    notAvailableReason text,
    mode               mode_type    NOT NULL,
    timeRemaining      smallint,
    settings           machine_settings
);


