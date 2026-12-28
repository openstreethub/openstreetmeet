# Spec Delta

## Purpose

Shares the meet with other devices in the venue, with no internet, while the
laptop stays the only one that writes the competition file.

## ADDED Requirements

### Requirement: Sharing is optional

The server SHALL be off until the user starts it, and SHALL run only while a meet
is open. Every feature of the scoring table SHALL work without it.

#### Scenario: Meet without a network

- **WHEN** the user never starts the server
- **THEN** the whole meet can be run on the laptop

#### Scenario: Router fails

- **WHEN** the router loses power during the meet
- **THEN** the table keeps declaring and judging, and no recorded event is lost

### Requirement: No internet needed

Devices SHALL need only a web browser and a connection to the laptop. Every page,
font and image SHALL come from the laptop.

#### Scenario: Router without internet

- **WHEN** the laptop and a phone are on a router with no internet
- **THEN** the phone joins and shows its page

### Requirement: The laptop is the only writer

A device SHALL never write the competition file. The laptop SHALL check each
request as if the table had made it, save the event, then confirm it to the
device and update every screen. A request sent twice SHALL count once.

#### Scenario: Connection lost while sending

- **WHEN** a device sends a request, loses the answer and sends it again
- **THEN** the log holds one event

### Requirement: Lost and restored connection

A device that loses the laptop SHALL show at once that its data may be old, and
SHALL reconnect by itself. Once reconnected, it SHALL show the current state
without a new code, also after the app has restarted.

#### Scenario: Phone out of range

- **WHEN** the speaker's phone loses the network for a minute
- **THEN** it shows that it is disconnected, then shows the current lifter once
  back

#### Scenario: App restarted

- **WHEN** the app restarts and opens the same meet
- **THEN** devices approved before the restart reconnect without joining again

### Requirement: Choice of network

The app SHALL work with any network that lets the devices reach the laptop: a phone
hotspot, the Wi-Fi of the venue, a cable or a router of the organizer. It SHALL
explain each setup and its limits, and SHALL require none of them.

#### Scenario: Nothing but a phone

- **WHEN** the organizer has no router and the laptop joins the hotspot of an
  official's phone
- **THEN** devices on that hotspot can join the laptop

#### Scenario: Network changed during the meet

- **WHEN** the Wi-Fi of the venue fails and the user picks a phone hotspot instead
- **THEN** the app shows a new QR code, devices join again with it, and the meet
  continues with no event lost

### Requirement: Help to connect

The app SHALL show the laptop's address and a QR code for the network the user
picks. It SHALL let the user test that another device reaches the laptop and, when
none does, list the likely causes and suggest another setup.

#### Scenario: Laptop on two networks

- **WHEN** the laptop is on a cable and on Wi-Fi
- **THEN** the user picks one and the QR code holds its address

#### Scenario: Devices cannot reach the laptop

- **WHEN** the user runs the test on the Wi-Fi of the venue and no device reaches the
  laptop
- **THEN** the app names the laptop's firewall and the Wi-Fi's isolation of devices
  as likely causes, and suggests a phone hotspot

### Requirement: One laptop per platform

Each platform SHALL have its own laptop and server. A page SHALL show the meet and
platform it is connected to.

#### Scenario: Two platforms on one network

- **WHEN** two laptops share the same network as platforms 1 and 2
- **THEN** a device that joined platform 2 shows platform 2 only
