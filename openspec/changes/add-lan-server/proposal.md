# Proposal

## Why

One computer with one screen is not enough on a busy platform: the speaker, the
loaders and the warm-up room each need their own view, and referees need devices
to vote. Venues often have no internet and no usable Wi-Fi.

## What Changes

- The app can serve web pages to devices on the local network. Nothing is
  installed on them, and no internet is needed.
- Only the app writes the competition file. Devices send requests; the app
  checks them, saves, then updates every screen.
- Devices join with a code for one role. The table approves every device that can
  send something, and can remove any device.
- First pages: audience view, speaker, loaders and warm-up room.
- No network is needed to run a meet. Organizers who want other devices use what
  the venue allows: a phone hotspot, the Wi-Fi in place, a cable or their own
  router. The app guides each setup and tests it.

Out of scope: referee devices, athlete tablets and the stream overlay, which are
separate changes; access from the internet; live merging of two platforms, which
stays a file merge; encrypted pages (HTTPS); a second computer that receives
every event to take over.

## Capabilities

### New Capabilities

- `lan-server`: serving the meet on the local network, and what happens when the
  network fails.
- `device-access`: joining, roles, approval and removal of devices.
- `live-views`: the speaker, loader and warm-up pages.

### Modified Capabilities

None.

## Decisions

- **Nothing to buy.** One computer and one projector run the whole meet. A phone
  hotspot is the first choice for other devices, since it needs no equipment and is
  private. The Wi-Fi of the venue works when it lets devices reach each other and
  strangers do not have its password. A router is only a tip for large meets.
- **No HTTPS.** A computer without a public name can only offer a self-signed
  certificate, which makes every phone show a security warning. The password of the
  network protects the traffic instead. As a consequence, browsers do not let the
  pages keep the screen awake or use the camera.
- **No live copy on a second computer.** The second backup folder limits the
  loss. A live copy must stop two computers from writing at once, which needs
  its own change.

## Open Questions

- Which iPhones and Android phones keep a hotspot running with no mobile signal, and
  how many devices can join each? To test on real phones before the design.

## Impact

- `apps/desktop`: a web server in the app, and pages sharing its components.
- Depends on `add-desktop-poc`, `add-audience-view` and
  `add-provisional-standings`.
