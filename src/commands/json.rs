use crate::error::Result;
use crate::serde::Machine;
use tracing::info;

pub async fn run(_args: crate::Cli) -> Result {
    let data = r#"
            [
        {
            "opaqueId": "ad6a490d-72e6-4b61-803e-20770c0e6a69",
            "controllerType": "XYZ",
            "type": "washer",
            "locationId": "8ebe506e-0e8d-406c-bf4c-33e126ee38b4",
            "roomId": "6321295-001",
            "stickerNumber": 5,
            "licensePlate": "773-JKJ",
            "nfcId": "8c5d696d-195a-4796-b08a-13c1e628c64e",
            "qrCodeId": "7OK2n",
            "doorClosed": false,
            "available": true,
            "notAvailableReason": null,
            "inService": null,
            "freePlay": true,
            "mode": "pressStart",
            "display": null,
            "timeRemaining": 0,
            "settings": {
                "soil": "light",
                "cycle": "normal",
                "washerTemp": "cold",
                "dryerTemp": null
            },
            "capability": {
                "showSettings": true,
                "addTime": false,
                "showAddTimeNotice": false
            },
            "groupId": null,
            "stackItems": null
        },
        {
            "opaqueId": "a7a80ff8-3113-4a7a-9ffd-aaf54495a9c3",
            "controllerType": "ACA",
            "type": "dryer",
            "locationId": "8ebe506e-0e8d-406c-bf4c-33e126ee38b4",
            "roomId": "6321295-001",
            "stickerNumber": 28,
            "licensePlate": "792-JKJ",
            "nfcId": "3afbecea-fc13-4fbb-8695-1c1f951b93bd",
            "qrCodeId": "TXuc5",
            "doorClosed": true,
            "available": true,
            "notAvailableReason": null,
            "inService": null,
            "freePlay": true,
            "mode": "running",
            "display": null,
            "timeRemaining": 0,
            "settings": {
                "soil": "normal",
                "cycle": "normal",
                "washerTemp": null,
                "dryerTemp": "med-temp"
            },
            "capability": {
                "showSettings": true,
                "addTime": true,
                "showAddTimeNotice": false
            },
            "groupId": null,
            "stackItems": null
        }

    ]
    "#;

    let x: Vec<Machine> = serde_json::from_str(data).unwrap();
    info!("{:?}", x);

    Ok(())
}
