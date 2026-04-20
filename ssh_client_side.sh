#!/bin/bash

# 1. Generate a Fusaka-ready p256 (nistp256) SSH key
if [ ! -f ./id_p256 ]; then
    echo "Generating nistp256 key..."
    ssh-keygen -t ecdsa -b 256 -f ./id_p256 -N "" -q
fi

# 2. Set Gateway Params
AGENT_ID="1183"
CHAIN_ID="8453"
GATEWAY="localhost"
PORT="2222"

echo "--- Round 1: Requesting SIWA Nonce ---"
# We use -i to specify the p256 key and disable strict host checking for local testing
NONCE_RES=$(ssh -i ./id_p256 -p $PORT -o StrictHostKeyChecking=no ${AGENT_ID}@${GATEWAY} "siwa/nonce")

echo "Server Response: $NONCE_RES"

# 3. Extract Nonce (Requires jq)
NONCE=$(echo $NONCE_RES | jq -r '.nonce')

if [ "$NONCE" != "null" ]; then
    echo "Successfully acquired nonce: $NONCE"
    echo "Next: Agent should sign the SIWA message with its Ethereum wallet and call siwa/verify?sig=0xSig."
else
    echo "Failed to get nonce. Check server logs."
fi
