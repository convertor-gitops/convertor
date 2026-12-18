import React from 'react'
import './convertor/bundle.js'

// The reference ships its Convertor design system as a browser bundle.
window.React = React
export const { Button, Icon, IconButton } = window.Convertor
