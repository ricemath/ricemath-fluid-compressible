% Made by r/tools/generate.py. Do not edit.
\name{prandtl_meyer_angle}
\alias{prandtl_meyer_angle}
\alias{prandtl_meyer_angle_f32}
\title{prandtl meyer angle}
\description{Tells you how far a flow has turned from Mach 1 to reach a given Mach number in an expansion. You need it to compute the speed after a corner.}
\usage{
prandtl_meyer_angle(gamma, mach)
prandtl_meyer_angle_f32(gamma, mach)
}
\arguments{
\item{gamma}{(no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.}
\item{mach}{(no unit): the flow speed divided by the speed of sound. It is finite and at least 1.}
}
\value{The Prandtl-Meyer angle (radian). It is 0 at Mach 1.}
